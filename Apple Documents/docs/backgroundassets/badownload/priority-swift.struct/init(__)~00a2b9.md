---
title: "init(_:)"
path: /documentation/backgroundassets/badownload/priority-swift.struct/init(_:)
url: https://developer.apple.com/documentation/backgroundassets/badownload/priority-swift.struct/init(_:)
kind: init
module: Background Assets
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# init(_:)

*Initializer*

Creates a priority using the specified integer value.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
init(_ rawValue: Int)
```

## Parameters

- `rawValue`: An integer that represents the desired priority. The system considers a high value more important than a low one. Provide a value that’s in the range [`min`](../../../swift/int/min.md) to [`max`](../../../swift/int/max.md).

## See Also

### Creating a priority

- [`init(rawValue:)`](init(rawvalue_)~856649.md) — Creates a priority using the specified raw value.
