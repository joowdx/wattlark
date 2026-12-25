# Specification Quality Checklist: Meters Instead of Plugs, With or Without an Account

**Purpose**: Validate specification completeness and quality before proceeding to planning
**Created**: 2026-12-25
**Feature**: [spec.md](../spec.md)

## Content Quality

- [x] No implementation details (languages, frameworks, APIs)
- [x] Focused on user value and business needs
- [x] Written for non-technical stakeholders
- [x] All mandatory sections completed

## Requirement Completeness

- [x] No [NEEDS CLARIFICATION] markers remain
- [x] Requirements are testable and unambiguous
- [x] Success criteria are measurable
- [x] Success criteria are technology-agnostic (no implementation details)
- [x] All acceptance scenarios are defined
- [x] Edge cases are identified
- [x] Scope is clearly bounded
- [x] Dependencies and assumptions identified

## Feature Readiness

- [x] All functional requirements have clear acceptance criteria
- [x] User scenarios cover primary flows
- [x] Feature meets measurable outcomes defined in Success Criteria
- [x] No implementation details leak into specification

## Notes

- The owner answered on 2026-12-25: the name is Meters; Shelly is added; a meter has as many channels as it supports;
  the account is inside the meter; built after 021.
- The owner's Shelly was found on the network the same day, with their OK: a Plus 1PM with one channel and a password.
- Maker and model names are in the spec because they are what the owner buys and sees, not how it is built.
- FR-002 (the renaming reaches all the way down) is about the code, because the owner asked for it in those words.
- Changed the same day, before the approval: Add by hand is gone. One button, Add meter, scans and takes an IP address,
  and the meter itself tells its maker, model and MAC address (AS2-10 to AS2-15, FR-026 to FR-029).
