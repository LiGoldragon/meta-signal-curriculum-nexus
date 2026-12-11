# Upgrades

## 0.3.0: generated meta greeting

The foundation is Signal 16.0.0 (f8483cd) and codec 0.41.0 (f95ddde)
with Protos e1d7e966. Translation takes translator-contract 0.4.0
from 2d7f0e5 and its caller type from translator 0.13.0 at ec49803.

Ethos Zero 41 emits `DIGEST` and the `signal::Contracted` implementation
for `Input`. This contract imports no namespaces. Its generated digest
replaces the greeting derived directly from the source text; `ETHOS` still
exposes that text.

`Configure`, `Observe` and their replies keep their shapes. A 0.2.1 peer
does not match the 0.3.0 greeting. Use the meta contract at both ends of
the Curriculum 0.4.4 meta socket; `curriculum-meta` reaches that socket
through the matched translator.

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
