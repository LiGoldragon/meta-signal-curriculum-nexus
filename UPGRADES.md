# Upgrades

## 0.4.1 — the docs tell the Signal 18 account

The `src/lib.rs` comment and `tests/contracted.rs` still said the contract
greets with the digest of its Ethos. That went with 0.4.0. They now say what
holds at signal 18: every generated type bears `::signal::Contracted` with its
own `CONTRACT_DIGEST`, and the greeting is `::signal::Greeting` on `Input`,
`Input`'s digest composed with `Output`'s.

Nothing breaks and no type changes. The greeting is unchanged,
`5648657340005355777` before and after; `tests/contracted.rs` now pins it.
Pins are unchanged. No action to upgrade.

## 0.4.0 — the 3cah line on Signal 18.0.0 (S18) and Ethos Zero 52.0.1 (E)

This is the 3cah line (branch `3cah-0c7a93`: the ModuleKind names in signal
meta, the legacy harness visibility) repinned on E and S18. The main-line
0.3.0 (`a750630`) is superseded by this release and should not be pinned;
take 0.4.0.

The contract takes signal 18.0.0 (1ba7c85), signal-curriculum-nexus 0.17.0
(2ef81e6, for `ModuleKind`; it is on the same S18 line), translator 0.14.0 (6c878ba)
as `shared-translator`, translator-contract 0.7.0 (ff0629a), datom-codec
0.41.0 (f95ddde) and the generator ethos-zero 52.0.1 (ffd49c2); protos stays
at 0.37.0 (e1d7e966). `src/generated/signal.rs` is regenerated at ethos-zero
52.0.1 from this line's own `ethos/signal.ethos`: every generated type now
bears `::signal::Contracted`, and `Input` bears `::signal::Greeting`.

- **Breaking, on the wire:** the Meta Signal greeting changes,
  `-503671026765914889` (0.2.5 on this line, Signal 13) to
  `5648657340005355777` (this release). Use the meta client built with the
  daemon.
- **Breaking, in Rust:** the hand-written `impl signal::Contracted for Input`
  is gone, since the generated impl replaces it; so are
  `Input::CONTRACT_SOURCE` and `Input::contract_digest()`. The greeting is
  `<Input as signal::Greeting>::GREETING`, and the authored source is still
  `ETHOS`. `Input` and `Output` each bear their own `CONTRACT_DIGEST`.
- `build.rs` compares `generated.rust`, which ethos-zero's `generate()` returns
  since 41.
- No type changes shape; the archive layout is unchanged.

To upgrade: repin this contract with signal 18.0.0, signal-curriculum-nexus
0.17.0 and translator 6c878ba / ff0629a together, read the greeting through
`Greeting`, and take the daemon and its meta client from this release.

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

## 0.2.0 settings under a revision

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

## 0.2.5: the kind table and the legacy harness visibility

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

The 0.2.3 build of branch 3cah-0c7a93 held its own copy of `ModuleKind`,
and 0.2.4 named the projection Skill; neither was released.
