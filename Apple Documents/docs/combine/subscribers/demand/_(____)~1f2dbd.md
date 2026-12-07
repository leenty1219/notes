---
title: "*(_:_:)"
path: /documentation/combine/subscribers/demand/*(_:_:)
url: https://developer.apple.com/documentation/combine/subscribers/demand/*(_:_:)
kind: op
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# *(_:_:)

*Operator*

Returns the result of multiplying a demand by an integer.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static func * (lhs: Subscribers.Demand, rhs: Int) -> Subscribers.Demand
```

## Discussion

When multiplying any value by `.unlimited`, the result is `.unlimited`. If the multiplication operation overflows, the result is `.unlimited`.

## See Also

### Performing mathematical operations

- [`*=(_:_:)`](_=(____)~ab8f7c.md) — Multiplies a demand by an integer, and assigns the result to the demand.
- [`+(_:_:)`](+(____)-2hdad~33cdc2.md) — Returns the result of adding two demands. When adding any value to `.unlimited`, the result is `.unlimited`.
- [`+(_:_:)`](+(____)-902we~7aac69.md) — Returns the result of adding an integer to a demand.
- [`+=(_:_:)`](+=(____)-20lis~2e2abc.md) — Adds two demands, and assigns the result to the first demand.
- [`+=(_:_:)`](+=(____)-3k1hv~48cb42.md) — Adds an integer to a demand, and assigns the result to the demand.
- [`-(_:_:)`](-(____)-1r0gm~a084d7.md) — Returns the result of subtracting one demand from another.
- [`-(_:_:)`](-(____)-6mw4s~a76493.md) — Returns the result of subtracting an integer from a demand.
- [`-=(_:_:)`](-=(____)-1d0m9~569094.md) — Subtracts one demand from another, and assigns the result to the first demand.
- [`-=(_:_:)`](-=(____)-9pwnc~0861b7.md) — Subtracts an integer from a demand, and assigns the result to the demand.
