---
title: "value(for:)"
path: /documentation/foundation/datecomponents/value(for:)
url: https://developer.apple.com/documentation/foundation/datecomponents/value(for:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# value(for:)

*Instance Method*

Returns the value of one of the properties, using an enumeration value instead of a property name.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func value(for component: Calendar.Component) -> Int?
```

## Discussion

The calendar and timeZone and isLeapMonth property values cannot be retrieved by this method.

## See Also

### Accessing Calendar Components

- [`setValue(_:for:)`](setvalue(__for_)~b572af.md) — Set the value of one of the properties, using an enumeration value instead of a property name.
- [`Calendar.Component`](../calendar/component.md) — An enumeration for the various components of a calendar date.
