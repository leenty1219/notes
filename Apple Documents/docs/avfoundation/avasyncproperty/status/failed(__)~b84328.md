---
title: "AVAsyncProperty.Status.failed(_:)"
path: /documentation/avfoundation/avasyncproperty/status/failed(_:)
url: https://developer.apple.com/documentation/avfoundation/avasyncproperty/status/failed(_:)
kind: case
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AVAsyncProperty.Status.failed(_:)

*Case*

A property value fails to load.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
case failed(NSError)
```

## Parameters

- `error`: An error object that describes the failure.

## See Also

### Status values

- [`AVAsyncProperty.Status.notYetLoaded`](notyetloaded.md) — The system hasn’t loaded a property value.
- [`AVAsyncProperty.Status.loading`](loading.md) — The system is loading the property.
- [`AVAsyncProperty.Status.loaded(_:)`](loaded(__)~bd704b.md) — A property value is ready to use.
