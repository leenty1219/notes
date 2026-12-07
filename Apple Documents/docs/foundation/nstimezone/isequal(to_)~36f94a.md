---
title: "isEqual(to:)"
path: /documentation/foundation/nstimezone/isequal(to:)
url: https://developer.apple.com/documentation/foundation/nstimezone/isequal(to:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isEqual(to:)

*Instance Method*

Indicates whether the receiver has the same name and data as the specified time zone.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isEqual(to aTimeZone: TimeZone) -> Bool
```

## Parameters

- `aTimeZone`: The time zone to compare with the receiver.

## Return Value

[`true`](../../swift/true.md) if `aTimeZone` and the receiver have the same name and data, otherwise [`false`](../../swift/false.md).
