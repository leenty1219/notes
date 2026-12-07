---
title: "AVAsyncProperty.Status.loaded(_:)"
path: /documentation/avfoundation/avasyncproperty/status/loaded(_:)
url: https://developer.apple.com/documentation/avfoundation/avasyncproperty/status/loaded(_:)
kind: case
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AVAsyncProperty.Status.loaded(_:)

*Case*

A property value is ready to use.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
case loaded(Value)
```

## Parameters

- `value`: A value for the property.

## See Also

### Status values

- [`AVAsyncProperty.Status.notYetLoaded`](notyetloaded.md) — The system hasn’t loaded a property value.
- [`AVAsyncProperty.Status.loading`](loading.md) — The system is loading the property.
- [`AVAsyncProperty.Status.failed(_:)`](failed(__)~b84328.md) — A property value fails to load.
