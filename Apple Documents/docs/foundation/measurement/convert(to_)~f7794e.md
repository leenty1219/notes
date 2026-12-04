---
title: "convert(to:)"
path: /documentation/foundation/measurement/convert(to:)
url: https://developer.apple.com/documentation/foundation/measurement/convert(to:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# convert(to:)

*Instance Method*

Converts the measurement to the specified unit.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
mutating func convert(to otherUnit: UnitType)
```

## Parameters

- `otherUnit`: A unit of the same `Dimension`.

## See Also

### Converting to Other Units

- [`converted(to:)`](converted(to_)~72fb39.md) — Returns a new measurement created by converting to the specified unit.
