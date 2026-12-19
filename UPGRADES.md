# Upgrades

## 0.3.1 — this line is superseded: pin `notion-emission-digest-3cah`

**The line this branch carries, the repin of the contract's main line, is superseded, and no consumer should pin it.** Curriculum and Flow are on the 3cah line, from the unmerged branch `3cah-0c7a93`. That line's repin is on the branch **`notion-emission-digest-3cah`**. Pin that branch.

Curriculum does not build against this line. It lacks the `Kinds`, `Placement`, `Projection` and `LegacyHarnessVisibility` that Curriculum's `src/configuration.rs` uses. The 3cah line greets with 5648657340005355777.

This release changes nothing but this note. It is numbered because every change to a source is a new version.

## 0.3.0 — on Signal 18.0.0 and Ethos Zero 52.0.1

The contract takes signal 18.0.0 (1ba7c85), translator 0.14.0 (6c878ba) as
`shared-translator`, translator-contract 0.7.0 (ff0629a), datom-codec 0.41.0
(f95ddde) and the generator ethos-zero 52.0.1 (ffd49c2); protos stays at
0.37.0 (e1d7e966). `src/generated/signal.rs` is regenerated at ethos-zero
52.0.1 from the unchanged `ethos/signal.ethos`: every generated type now bears
`::signal::Contracted`, and `Input` bears `::signal::Greeting`.

- **Breaking, on the wire:** the Meta Signal greeting changes,
  `2683046829810769140` to `-3483072338404479520`. Use the meta client built
  with the daemon.
- **Breaking, in Rust:** the hand-written `impl signal::Contracted for Input`
  is gone, since the generated impl replaces it; so are
  `Input::CONTRACT_SOURCE` and `Input::contract_digest()`. The greeting is
  `<Input as signal::Greeting>::GREETING`, and the authored source is still
  `ETHOS`. `Input` and `Output` each bear their own `CONTRACT_DIGEST`.
- `build.rs` compares `generated.rust`, which ethos-zero's `generate()` returns
  since 41.
- No type changes shape; the archive layout is unchanged.

To upgrade: repin this contract with signal 18.0.0 and translator 6c878ba /
ff0629a together, read the greeting through `Greeting`, and take the daemon
and its meta client from this release.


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
