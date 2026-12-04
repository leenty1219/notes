---
title: "<(_:_:)"
path: /documentation/combine/subscribers/demand/_(_:_:)-8nf1g
url: https://developer.apple.com/documentation/combine/subscribers/demand/_(_:_:)-8nf1g
kind: op
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# <(_:_:)

*Operator*

Returns a Boolean that indicates whether the first demand requests fewer elements than the second.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static func < (lhs: Subscribers.Demand, rhs: Subscribers.Demand) -> Bool
```

## Discussion

If both sides are `.unlimited`, the result is always `false`. If `lhs` is `.unlimited`, then the result is always `false`. If `rhs` is `.unlimited` then the result is always `true`. Otherwise, this operator compares the demands’ `max` values.

## See Also

### Comparing demands

- [`==(_:_:)`](==(____)-4oy8i~fff03c.md) — Returns a Boolean value that indicates whether a given number of elements matches the request of a given demand.
- [`==(_:_:)`](==(____)-7246z~f25944.md) — Returns a Boolean value that indicates whether a demand requests the given number of elements.
- [`!=(_:_:)`](!=(____)-3j2h8~4f23c0.md) — Returns a Boolean value that indicates whether an integer is unequal to a demand.
- [`!=(_:_:)`](!=(____)-2dj1p~432136.md) — Returns a Boolean value that indicates whether a demand isn’t equal to an integer.
- [`<(_:_:)`](_(____)-1wuod~6c820b.md) — Returns a Boolean that indicates a given number of elements is less than the maximum specified by the demand.
- [`<(_:_:)`](_(____)-ciby~d4a54d.md) — Returns a Boolean that indicates whether the demand requests fewer than the given number of elements.
- [`<=(_:_:)`](_=(____)-5f62z~6e5332.md) — Returns a Boolean value that indicates a given number of elements is less than or equal the maximum specified by the demand.
- [`<=(_:_:)`](_=(____)-2otvi~00dab4.md) — Returns a Boolean that indicates whether the demand requests fewer or the same number of elements as the given integer.
- [`<=(_:_:)`](_=(____)-9cywv~cd2e67.md) — Returns a Boolean value that indicates whether the first demand requests fewer or the same number of elements as the second.
- [`>(_:_:)`](_(____)-35p6f~33344f.md) — Returns a Boolean that indicates a given number of elements is greater than the maximum specified by the demand.
- [`>(_:_:)`](_(____)-4k1xp~a79097.md) — Returns a Boolean that indicates whether the demand requests more than the given number of elements.
- [`>(_:_:)`](_(____)-74yle~5bc44e.md) — Returns a Boolean that indicates whether the first demand requests more elements than the second.
- [`>=(_:_:)`](_=(____)-6lv9s~a8d749.md) — Returns a Boolean that indicates a given number of elements is greater than or equal to the maximum specified by the demand.
- [`>=(_:_:)`](_=(____)-28c1e~526966.md) — Returns a Boolean that indicates whether the first demand requests more or the same number of elements as the second.
- [`>=(_:_:)`](_=(____)-5xnt~3d4c25.md) — Returns a Boolean that indicates whether the first demand requests more or the same number of elements as the second.
