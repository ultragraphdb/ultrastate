## ADDED Requirements

### Requirement: A covering search
The crate SHALL offer a search that keeps, of the states with equal *control*, only those that no other kept state
*covers*. The model SHALL give the control of a state, whether one state covers another of equal control, and for each
property whether it is *preserved*: when it holds in a state, it holds in each state that one covers. The documentation
SHALL state what a model must satisfy for the result to be sound, and that the search does not check it.

The search SHALL compare controls whole, not by fingerprint. It SHALL report a violation of any property in a kept state,
with a path to it. When it completes without one, it SHALL report the preserved properties as covered and SHALL name every
other property as not covered. It SHALL count the states kept and expanded, and SHALL NOT call them the reachable states.
A run ended by a bound SHALL fail and name the bound. A model with an `eventually` or a `sometimes` property, or with
fairness, SHALL be refused.

#### Scenario: Every reachable state is covered
- **WHEN** a model that satisfies the conditions is explored in full and by the covering search
- **THEN** each reachable state is covered by a kept state, and each kept state is reachable

#### Scenario: A kept state is overtaken
- **WHEN** the search reaches a state that covers one it kept and has not expanded
- **THEN** it drops the earlier state without expanding it

#### Scenario: A property that is not preserved
- **WHEN** the search completes on a model with a property declared as not preserved, and no kept state violates it
- **THEN** the report names the property as not covered, and does not say that it holds

#### Scenario: A violation
- **WHEN** a kept state violates a property, preserved or not
- **THEN** the report names the property and gives a path that leads from an initial state to that state

#### Scenario: A property about behaviours
- **WHEN** the model has an `eventually` property
- **THEN** the search is refused before it starts, and the error names the property

#### Scenario: A model that breaks the conditions
- **WHEN** a model's step depends on the part of the state that the order compares
- **THEN** the comparison with the full exploration, which the tests of the search make, fails
