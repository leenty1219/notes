---
title: "addingTimeInterval(_:)"
path: /documentation/foundation/nsdate/addingtimeinterval(_:)
url: https://developer.apple.com/documentation/foundation/nsdate/addingtimeinterval(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addingTimeInterval(_:)

*Instance Method*

Returns a new date object that is set to a given number of seconds relative to the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addingTimeInterval(_ ti: TimeInterval) -> Self
```

## Parameters

- `ti`: The number of seconds to add to the receiver. Use a negative value for seconds to have the returned object specify a date before the receiver.

## Return Value

A new `NSDate` object that is set to `seconds` seconds relative to the receiver. The date returned might have a representation different from the receiver’s.

## See Also

### Related Documentation

- [`timeIntervalSince(_:)`](timeintervalsince(__)~1125cb.md) — Returns the interval between the receiver and another given date.
