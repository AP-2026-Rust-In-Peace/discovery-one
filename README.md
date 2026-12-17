# Autonomous Ship — AP-2026-Rust-In-Peace

An autonomous **Reinforcement Learning (`rurel`) Ship** written in Rust for the **Advanced Programming Course Project (A.Y. 2026/2027)**.

This crate implements a competitive, turn-based AI agent that navigates a hexagonal archipelago under changing wind, visits islands to gather clues about a hidden treasure, manages hull integrity around reefs, interacts with rival ships via bombardment and alliances, and enforces strict separation between **training** and **runtime execution** through Rust's type system.

---

## Table of Contents

1. [Project Overview & Goals](#1-project-overview--goals)
2. [Architecture & Module Structure](#2-architecture--module-structure)
3. [Key Design Decisions](#3-key-design-decisions)
4. [MDP Formulation (`rurel`)](#4-mdp-formulation-rurel)
5. [Action Legality Rules](#5-action-legality-rules)
6. [Reward Shaping Design](#6-reward-shaping-design)
7. [Current Implementation Status](#7-current-implementation-status)
8. [Roadmap & Next Steps](#8-roadmap--next-steps)
9. [Development, Testing & Compliance](#9-development-testing--compliance)

---

## 1. Project Overview & Goals

The game runs in a single process using `crossbeam-channel` for thread-safe communication between the **Admiralty** (referee) and six autonomous **Ships**. Each round, a Ship receives a `ShipView` snapshot and must reply with one `Action` before `round_deadline_ms` (default: 500 ms).

### Design Goals
* **No runtime training overhead:** Separate offline learning (`TrainingShip`) from fast, deterministic decision-making (`TrainedShip`).
* **Map-size independence:** Represent states using relative features rather than absolute `Cell` coordinates, because `archipelago_radius` has no upper bound.
* **Strict compliance:** No `unsafe` code, deterministic data structures (`BTreeSet` over `HashSet` where iteration order matters), clean `rustfmt` formatting, and zero `cargo clippy -W clippy::pedantic` warnings.

---

## 2. Architecture & Module Structure

    src/
    ├── lib.rs             # Generic Ship<T, A> struct, ShipTrait<T> impls, TrainingShip/TrainedShip aliases
    ├── phase.rs           # Zero-cost typestate markers: Training, Trained, AgentPhase
    └── agent/
        ├── mod.rs         # ShipAgent<A: AgentPhase> facade
        ├── agent.rs       # ShipState<'a, T>, manual Clone/Eq/Hash, and rurel MDP trait impls
        ├── legal.rs       # ShipAction enum, into_protocol(), and legal_actions()
        ├── reward.rs      # compute_reward() action/state reward shaping
        ├── training.rs    # ShipAgent<Training>::train_step() entry point
        └── trained.rs     # ShipAgent<Trained>::act_step() entry point

### Module Responsibilities
* **`src/phase.rs`**: Defines the phase markers `Training` and `Trained` along with the `AgentPhase` trait.
* **`src/lib.rs`**: Exposes `TrainingShip<T>` and `TrainedShip<T>` aliases over `Ship<T, A>`, both implementing `ShipTrait<T>` using `ShipChannelManager<T>`.
* **`src/agent/mod.rs`**: Declares the internal agent submodules and wraps `PhantomData<A>` in `ShipAgent<A: AgentPhase>`.
* **`src/agent/agent.rs`**: Defines `ShipState<'a, T: Map>` and wires it to `rurel::mdp::State` and `rurel::mdp::Agent`.
* **`src/agent/legal.rs`**: Defines the hashable `ShipAction` enum, maps it to `messages::harness_prelude::Action`, and filters legal moves from `ShipView`.
* **`src/agent/reward.rs`**: Encapsulates reward shaping logic for movement, mooring, clue gathering, combat, alliances, declarations, and holding position.
* **`src/agent/training.rs`** & **`src/agent/trained.rs`**: Separate entry points for offline Q-learning (`train_step`) and live turn execution (`act_step`).

---

## 3. Key Design Decisions

### Compile-Time Typestate Pattern
Both `Ship<T, A>` and `ShipAgent<A>` use `PhantomData<A>` constrained by `A: AgentPhase`. This guarantees at compile time that:
* `train_step()` is only callable on `ShipAgent<Training>`.
* `act_step()` is only callable on `ShipAgent<Trained>`.
* The public API only exposes `TrainingShip<T>` and `TrainedShip<T>`.

### Local `ShipAction` Enum vs. `messages::Action`
The shared `messages::harness_prelude::Action` enum is `#[non_exhaustive]` and does **not** derive `Hash`, which `rurel::mdp::State::A` requires. Rather than modifying the shared crate or fighting Rust's orphan rule:
* We define `ShipAction` locally with `#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]`.
* `ShipAction::Move(Direction)` stores a relative hex direction instead of an absolute `Cell`, allowing learned policies to generalize across maps of any radius.
* `ShipAction::into_protocol(self, current_pos: Cell)` converts `ShipAction` into `Action` immediately before sending on the channel.

### Compact, Map-Independent `ShipState`
`ShipState<'a, T: Map>` implements `PartialEq`, `Eq`, and `Hash` over a compact subset of fields rather than raw coordinates, map pointers, or full clue sets:
* **Wind direction:** `wind_at(self.weather_seed, self.round)`
* **Hull integrity:** `self.current_hull`
* **Declaration readiness:** `self.can_declare_here`
* **Eliminated rivals:** `self.known_sunk` (`&'a BTreeSet<ShipId>`)
* **Exploration progress:** `self.seen_islands.len()` and `self.clues.len()`
* **Action context:** `self.action`

---

## 4. MDP Formulation (`rurel`)

The agent targets `rurel`'s Markov Decision Process traits (`State` and `Agent`):
* **State (`ShipState<'a, T>`):** Holds borrowed references to read-only game context (`map`, `params`, `known_sunk`) and owned per-ship progress (`seen_islands`, `clues`, `current_hull`, `round`, `moored_at`).
* **Actions (`ShipAction`):** `Move(Direction)`, `Moor(IslandId)`, `AskClue`, `Bombard(ShipId)`, `ProposeAlliance(ShipId)`, `AcceptAlliance(ShipId)`, `BreakAlliance`, `Declare`, and `Hold`.
* **Deterministic Containers:** Uses `BTreeSet` for `known_sunk`, `seen_islands`, and `clues` to comply with the project's determinism rules.

---

## 5. Action Legality Rules

`legal_actions(state: &ShipState<'_, T>, view: &ShipView) -> Vec<ShipAction>` enforces the game's core rules before the agent chooses an action:

| Action | Filtering Condition |
| :--- | :--- |
| **`Declare`** | Allowed when `state.can_declare_here` is `true`. |
| **`AskClue`** | Allowed when `moored` is `true`. |
| **`Move(dir)`** | Checks all 6 hex directions; excludes moves directly into the wind (`relative_angle == 3`), outside the map, into `Island`/`Cliff` land, onto lethal `Rock` cells (`hull <= rock_damage`), or into cells occupied by another ship. |
| **`Moor(island)`** | When not already moored, collects unique adjacent `Terrain::Island(id)` neighbours into a `BTreeSet`. |
| **`Bombard(target)`** | Allowed for non-sunk rivals whose position is visible (`visible(...)`) and within `params.bombard_range`. |
| **`BreakAlliance`** | Allowed when `ally.is_some()`. |
| **`Hold`** | Always included as a safe fallback. |

*(Note: `ProposeAlliance` and `AcceptAlliance` exist in `ShipAction` and `into_protocol`, and are pending filtering logic in `legal_actions`.)*

---

## 6. Reward Shaping Design

`compute_reward(ctx: &ShipState<T>) -> f64` structures incentives across three tiers (`LOW_REWARD`, `MEDIUM_REWARD`, `HIGH_REWARD`, currently stubbed at `0.0`):
* **`Move { to }`:** Penalizes entering `Terrain::Rock` cells—moderately when hull is healthy, and severely (`HIGH_REWARD`) when `current_hull <= 2`.
* **`Moor { island }`:** Rewards mooring at unseen islands (`+MEDIUM_REWARD`) and penalizes revisiting already-seen islands (`-HIGH_REWARD`) until repair/full-clue checks are added.
* **`ProposeAlliance` / `AcceptAlliance` / `BreakAlliance`:** Scales alliance bonus/penalty dynamically based on remaining afloat ships (`ShipId::ALL.len()` vs. `known_sunk.len()`).
* **`Declare`:** Evaluates whether all collected `clues` hold for `ctx.my_position`; penalizes invalid declarations with `-HIGH_REWARD`.
* **`Hold`:** Penalizes holding in open water (`moored_at.is_none()`) with `-HIGH_REWARD`.
* **`AskClue` & `Bombard`:** Placeholder branches ready for clue-count and estimated-enemy-HP shaping.

---

## 7. Current Implementation Status

| Component | File(s) | Status | Notes |
| :--- | :--- | :--- | :--- |
| Typestate Ship & Agent | `phase.rs`, `lib.rs`, `agent/mod.rs` | Complete | Exports `TrainingShip<T>` and `TrainedShip<T>` implementing `ShipTrait<T>`. |
| `ShipAction` & Protocol Mapping | `agent/legal.rs` | Complete | Covers all 9 `Action` variants with `into_protocol()`. |
| Legality Filtering | `agent/legal.rs` | Mostly Complete | Wind, terrain, lethal rocks, occupancy, mooring, bombardment, `BreakAlliance`, `Declare`, and `Hold` implemented. |
| `ShipState` & Hashing | `agent/agent.rs` | Complete | Manual `Clone`, `PartialEq`, `Eq`, and `Hash` implemented. |
| Reward Shaping | `agent/reward.rs` | In Progress | Control flow complete; constants are `0.0` with `TODO`s for full-strength clues, repairs, and enemy HP tracking. |
| `rurel` Trait Hooks | `agent/agent.rs` | Stubbed | `State::reward`, `State::actions`, and `Agent::take_action` are currently `todo!()`. |
| Training & Inference Loops | `training.rs`, `trained.rs` | Stubbed | `train_step()` and `act_step()` skeletons ready; `rurel::AgentTrainer` and Q-table persistence pending. |

---

## 8. Roadmap & Next Steps

1. **Connect MDP Traits (`agent/agent.rs`)**
   * Delegate `State::reward` to `compute_reward` and `State::actions` to `legal_actions`.
   * Implement `Agent::take_action` to advance `round`, update `my_position` / `current_hull` / `moored_at`, and apply rock damage once on entry.
2. **Finalize Reward Constants & `TODO`s (`agent/reward.rs`)**
   * Tune non-zero values for `LOW_REWARD`, `MEDIUM_REWARD`, and `HIGH_REWARD`.
   * Track full-strength vs. weakened clues per island, island repair availability, and estimated enemy hull damage.
3. **Complete Alliance Generation (`agent/legal.rs`)**
   * Add `ProposeAlliance` and `AcceptAlliance` action generation when `ally.is_none()`.
4. **Implement Training & Runtime Execution (`training.rs`, `trained.rs`, `lib.rs`)**
   * Run `rurel::AgentTrainer` inside `ShipAgent<Training>::train_step()` and export the learned policy.
   * Load the learned policy in `ShipAgent<Trained>::act_step()` and connect `TrainedShip::run()` to the `ShipChannelManager` `Welcome` / `RoundOpen` / `Submit` loop.
5. **Testing & Verification**
   * Add unit and `proptest` suites covering `legal_actions` (wind blocking, rock lethality, line of sight) and `compute_reward`.
   * Add integration tests verifying the ship survives a game where rivals ignore it or send invented clues.

---

## 9. Development, Testing & Compliance

The project enforces `rustfmt` and strict Clippy lints across all workspace members:

    # Format check
    cargo fmt --check

    # Strict pedantic lint check (required: zero warnings)
    cargo clippy -W clippy::pedantic

    # Run tests
    cargo test