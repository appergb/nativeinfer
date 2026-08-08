# ADR 0006: Select License and Contribution Policy Pending Rights Confirmation

- Status: Accepted — activation pending rights confirmation
- Date: 2026-08-09
- Decision owners: Project owner and Main Agent

## Context

NativeInfer is publicly visible, but the repository currently has no root `LICENSE`,
`DCO.md`, `CONTRIBUTING.md`, or `NOTICE`. Public visibility is not a source-code
license grant. The factual rights holder and authorization basis for the tracked work
have not been confirmed in a record that can support a license grant.

The project needs a selected future policy so that future release and contribution
work has a defined direction, while preserving the current boundary: no claim that
the repository is licensed or legally open source for reuse, and no invitation to
submit implementation contributions under terms that are not yet operational.

## Decision

Select the following policy for NativeInfer source code and documentation **only when
the actual rights holder or an authorized subject has recorded the factual
copyright/authorization basis and activates the tracked policy files**:

1. The intended outbound license is Apache License 2.0 (`Apache-2.0`).
2. The intended inbound rule is inbound = outbound. An accepted external
   implementation contribution will be offered under Apache-2.0 and will require a
   per-commit Developer Certificate of Origin (DCO) 1.1 sign-off.
3. No CLA is required or introduced. DCO is an attestation, not an ownership
   assignment, employment-rights investigation, or substitute for provenance review.

The required DCO text is the following complete, unmodified Developer Certificate of
Origin 1.1 text. It is recorded here to fix the selected policy text; it is **not** a
currently operational repository contribution policy.

```text
Developer Certificate of Origin
Version 1.1

Copyright (C) 2004, 2006 The Linux Foundation and its contributors.

Everyone is permitted to copy and distribute verbatim copies of this
license document, but changing it is not allowed.


Developer's Certificate of Origin 1.1

By making a contribution to this project, I certify that:

(a) The contribution was created in whole or in part by me and I
    have the right to submit it under the open source license
    indicated in the file; or

(b) The contribution is based upon previous work that, to the best
    of my knowledge, is covered under an appropriate open source
    license and I have the right under that license to submit that
    work with modifications, whether created in whole or in part
    by me, under the same open source license (unless I am
    permitted to submit under a different license), as indicated
    in the file; or

(c) The contribution was provided directly to me by some other
    person who certified (a), (b) or (c) and I have not modified
    it.

(d) I understand and agree that this project and the contribution
    are public and that a record of the contribution (including all
    personal information I submit with it, including my sign-off) is
    maintained indefinitely and may be redistributed consistent with
    this project or the open source license(s) involved.
```

## Activation Prerequisite and Current Boundary

Before the actual rights holder or an authorized subject records the applicable
source/documentation work's factual copyright or authorization basis, do not add
root `LICENSE`, `DCO.md`, `CONTRIBUTING.md`, or `NOTICE` files. In particular:

- this ADR itself grants no copyright, patent, redistribution, or trademark rights;
- the repository is not represented as licensed or legally open source for reuse;
- external implementation contributions must not be accepted or merged; and
- crates remain `publish = false`; this ADR does not authorize crates.io publication,
  binary distribution, runtime distribution, or model distribution.

Once activation is authorized, the root `LICENSE` must contain the official,
unmodified Apache-2.0 text; `DCO.md` must contain the complete, unmodified DCO 1.1
text above; and `CONTRIBUTING.md` must define the contribution workflow without
claiming that DCO is legal clearance. This ADR does not authorize adding those files
before the prerequisite is met.

`NOTICE` remains evidence-led. Do not create a project-only placeholder; add or
assemble it only when verified project attribution or a distributed dependency's
notice-propagation obligation requires it.

## Artifact Boundary

Apache-2.0 selection for NativeInfer source and documentation does not license,
relicense, authorize redistribution of, or otherwise settle terms for model weights,
runtime binaries, drivers, upstream code, downloaded caches, or converted/quantized
artifacts. Every model, runtime, and conversion artifact requires an independent
provenance, license/notice, security, and redistribution review before distribution.

## Consequences

- Future policy activation has one recorded direction: Apache-2.0, DCO 1.1,
  inbound = outbound, and no CLA.
- Current source remains without a license grant until the rights-confirmation and
  tracked-policy activation prerequisite is met.
- [ADR 0002](0002-launch-support-tiers.md) and
  [ADR 0003](0003-initial-minimum-os-baseline.md) retain their separate support and
  platform decisions; this ADR authorizes no release or support claim.

## Non-Changes

This is an engineering-governance record, not legal advice or a current license
grant. It does not identify a copyright holder, create an organization or trademark
right, accept a contribution, enable publishing, select a backend, or approve any
runtime, model, or conversion artifact for redistribution.
