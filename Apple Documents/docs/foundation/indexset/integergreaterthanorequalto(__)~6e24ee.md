---
title: "integerGreaterThanOrEqualTo(_:)"
path: /documentation/foundation/indexset/integergreaterthanorequalto(_:)
url: https://developer.apple.com/documentation/foundation/indexset/integergreaterthanorequalto(_:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# integerGreaterThanOrEqualTo(_:)

*Instance Method*

Returns an integer contained in `self` which is greater than or equal to `integer`, or `nil` if a result could not be found.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func integerGreaterThanOrEqualTo(_ integer: IndexSet.Element) -> IndexSet.Element?
```

## See Also

### Finding Elements

- [`integerLessThanOrEqualTo(_:)`](integerlessthanorequalto(__)~54acf2.md) — Returns an integer contained in `self` which is less than or equal to `integer`, or `nil` if a result could not be found.
- [`integerGreaterThan(_:)`](integergreaterthan(__)~431db7.md) — Returns an integer contained in `self` which is greater than `integer`, or `nil` if a result could not be found.
- [`integerLessThan(_:)`](integerlessthan(__)~aa7ae3.md) — Returns an integer contained in `self` which is less than `integer`, or `nil` if a result could not be found.
