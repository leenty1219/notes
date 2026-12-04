---
title: "bufferSize"
path: /documentation/os/oslogmessage/buffersize
url: https://developer.apple.com/documentation/os/oslogmessage/buffersize
kind: property
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# bufferSize

*Instance Property*

The byte size of the buffer that the logging system receives.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
var bufferSize: Int { get }
```

## See Also

### Getting the Message Details

- [`interpolation`](interpolation.md) — The log message’s string interpolation.
- [`maxOSLogArgumentCount`](../maxoslogargumentcount.md) — The maximum number of interpolated expressions that a log message may contain.
