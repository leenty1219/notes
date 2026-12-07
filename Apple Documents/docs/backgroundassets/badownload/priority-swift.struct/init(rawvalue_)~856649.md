---
title: "init(rawValue:)"
path: /documentation/backgroundassets/badownload/priority-swift.struct/init(rawvalue:)
url: https://developer.apple.com/documentation/backgroundassets/badownload/priority-swift.struct/init(rawvalue:)
kind: init
module: Background Assets
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# init(rawValue:)

*Initializer*

Creates a priority using the specified raw value.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
init(rawValue: Int)
```

## Parameters

- `rawValue`: An integer that represents the desired priority. The system considers a high value more important than a low one. Provide a value that’s in the range [`min`](../../../swift/int/min.md) to [`max`](../../../swift/int/max.md).

## See Also

### Creating a priority

- [`init(_:)`](init(__)~00a2b9.md) — Creates a priority using the specified integer value.
