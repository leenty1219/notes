---
title: "millimolesPerLiter(withGramsPerMole:)"
path: /documentation/foundation/unitconcentrationmass/millimolesperliter(withgramspermole:)
url: https://developer.apple.com/documentation/foundation/unitconcentrationmass/millimolesperliter(withgramspermole:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# millimolesPerLiter(withGramsPerMole:)

*Type Method*

Returns the millimoles per liter unit with the specified number of grams per mole.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class func millimolesPerLiter(withGramsPerMole gramsPerMole: Double) -> UnitConcentrationMass
```

## Parameters

- `gramsPerMole`: The mass, in grams, for a mole of a given constituent.

## Return Value

A unit expressing millimoles per liter with the specified molar mass.

## See Also

### Accessing Predefined Units

- [`gramsPerLiter`](gramsperliter.md) — The grams per liter unit of concentration.
- [`milligramsPerDeciliter`](milligramsperdeciliter.md) — The milligrams per deciliter unit of concentration.
