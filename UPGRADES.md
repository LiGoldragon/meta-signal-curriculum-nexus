# Upgrades

## 0.2.10 — ordinary Signal 0.20.0

Use this Meta release with ordinary Signal 0.20.0. Only the ordinary
greeting changes; the Meta Ethos, setting archives and Matrix format
are unchanged. A missing Main branch is reported as
`Awaiting.[ EditionMainBranch ]` in the configuration's readiness.

## 0.2.9 — reject a Main-branch value an edition cannot name

`ConfigureRefused.InvalidEditionMainBranch` carries the proposed name.
The configured value uses the same bare-name rule as an authored edition.
This changes the greeting and the Configure refusal, not the stored
`Set` or Matrix format. Match it with ordinary Signal 0.19.0.

## 0.2.7 — the configured Main branch for edition lookup

`EditionMainBranch` holds the ordinary Signal's `BranchName`. It is
appended to `SettingName` and `Set`, leaving the existing discriminants
unchanged. Set it with `Configure.{ None EditionMainBranch.Main }`.
The changed Meta greeting requires the matching Meta client and daemon;
this candidate takes ordinary Signal 0.18.0.

## 0.2.6 — typed edition values

`FrontMatterValue.Edition` is a value rule for the configuration's
`{ edition SingleLine Edition }` row. It is appended after `AnyValue` and
`OneOf`; neither of their archive discriminants or payloads changes. The
Meta Signal greeting changes; use the Meta client built with the daemon.
The ordinary Curriculum Signal is unchanged.

## 0.2.5 — the kind table and the legacy harness visibility

Kinds is an additional required setting for Curriculum 0.4.11. Its rows
hold the authored kind name, placement (System or Prompt) and projection
(LegacyHarness or Never): LegacyHarness lets a module whose front matter
visibility is legacy-harness appear as a skill to the legacy harnesses,
and leaves the word Skill to the Skill kind alone. A row's name is
signal-curriculum-nexus 0.16.0's `ModuleKind`, imported, so the kind a
row names and the kind a module identity carries are one type.

LegacyHarnessVisibility is a further required setting,
`LegacyHarnessVisibility.{ <FrontMatterKey> <FrontMatterWord> }`: the
front matter key and the word in it that let a module of a
LegacyHarness kind appear as a skill to the legacy harnesses. Curriculum's
reference is `{ visibility legacy-harness }`. Configure both from Curriculum's
reference data before expecting readiness. Existing settings keep their
discriminants.

## 0.2.4 — unreleased

Used Signal's `ModuleKind` and named the projection `Skill`. Replaced by 0.2.5.

## 0.2.3 — unreleased

Branch `3cah-0c7a93` held its own `ModuleKind` for configured kinds.

## 0.2.2 — authored front matter

`FrontMatter` adds a setting for the startup renderer's ordered table of
key, continuation and value rules. `Configure` replaces the whole table;
`Observe` returns it. For example,
`Configure.{ None FrontMatter.[ { description Continued AnyValue } ] }`
sets a table that accepts just `description`, including continuation lines.
The Meta Signal greeting changes; use the meta client built with the daemon.

## 0.2.1 — dependency revision

The meta contract takes its translation traits from translator
`86999b7`, the revision used by Curriculum 0.4.3. It needs no direct
nexus dependency. The Ethos source, Signal greeting and archive layout
are unchanged.

## 0.2.0 — settings under a revision

The contract is rebuilt on the codec every crate of Flow 58d9a7a takes: signal
13.0.0 (5864ab82), datom-codec 0.40.0 (740e59ca), protos 0.37.0 (e1d7e966)
and the generator ethos-zero 36.0.0 (e6081fcc). `Input` implements
`signal::Contracted` with `ethos/signal.ethos` as its `CONTRACT_SOURCE`,
exposed as `ETHOS`. The `datom` feature turns on `signal/datom`, and the
generated module is `generated::signal`, so `signal::Contracted` names the
crate and not the module.

The `translating` feature is new: under it `Input` implements
`translator_contract::Enveloping` (translator 08f3f45; the Caller is
translator 834a40c's) and `Output` implements `Answered`, each carrying the
value as it is, so the shared translator adapter serves Curriculum's meta
text.

The old lane is removed whole. `Set::MatchedExchangeBudget`,
`Input::MatchedExchangeBudget`, `MatchedExchangeMilliseconds`,
`ConfigureRefusal`, `Output::MatchedExchangeBudgetObserved`,
`Output::Unavailable`, `Output::InvalidRequest` and `src/exchange.rs`, with its
tokio socket helper and the `tokio`, `mio` and `tracing` edges it needed, are
gone: Curriculum no longer serves a matched exchange, so it has no budget to
set, and the serving Nexus carries the frames.

The new lane sets and observes Curriculum's settings under a revision:

- `Set` is one setting: `PsycheRepository`, `MindContext`, `FieldContext`,
  `RefreshProgram`, `RecordsDirectory` (each a `Path`) and `RolesFile`
  (`Option<Path>`; `RolesFile.None` clears it).
- `Configure.{ Option<ConfigurationRevision> Set }`: `None` is unconditional,
  `Some` is compared with the stored revision and a mismatch is
  `ConfigurationRefusal::StaleRevision`. An accepted `Configure` bumps the
  revision by one and is stored before `Configured` is answered; a refused one,
  or one whose store fails (`ConfigurationRefusal::Unavailable`), changes
  nothing.
- `Observe` answers `CurrentConfiguration`: the revision, each setting that is
  set in `SettingName` order, and the `Readiness`. `Readiness::Ready` needs
  the five required settings; `Awaiting` lists those still unset, in
  `SettingName` order. `RolesFile` is optional.
- There is no validation at `Configure`: a path is stored as given and a value
  that cannot be used is reported where it is used. There is no `Invalid`, no
  `NotAuthorized` and no per-key read.

Callers move with Curriculum 0.4.0 and a Flow after 0.99, together: a 0.1.x
frame must not be decoded as a 0.2.0 one.
