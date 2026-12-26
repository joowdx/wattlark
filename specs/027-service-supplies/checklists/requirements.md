# Specification Quality Checklist: What a service uses

**Purpose**: Validate specification completeness and quality before proceeding to planning
**Created**: 2026-12-27
**Feature**: [spec.md](../spec.md)

## Content Quality

- [x] No implementation details (languages, frameworks, APIs)
- [x] Focused on user value and business needs
- [x] Written for non-technical stakeholders
- [x] All mandatory sections completed

## Requirement Completeness

- [ ] No [NEEDS CLARIFICATION] markers remain
- [ ] Requirements are testable and unambiguous
- [x] Success criteria are measurable
- [x] Success criteria are technology-agnostic (no implementation details)
- [ ] All acceptance scenarios are defined
- [x] Edge cases are identified
- [x] Scope is clearly bounded
- [x] Dependencies and assumptions identified

## Feature Readiness

- [ ] All functional requirements have clear acceptance criteria
- [x] User scenarios cover primary flows
- [x] Feature meets measurable outcomes defined in Success Criteria
- [x] No implementation details leak into specification

## Notes

- The four open points are one question: whether a service can be sold when there is too little of what it uses (FR-013,
  AS2-7). FR-014 has its scenario together with that answer.
- Readings for the owner to confirm when approving: a spec of its own beside 024; the stock goes down at the sale; a
  package can leave out what its parts use; products and packages use nothing of their own.
