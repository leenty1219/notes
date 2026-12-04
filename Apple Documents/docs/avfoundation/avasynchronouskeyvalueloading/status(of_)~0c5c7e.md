---
title: "status(of:)"
path: /documentation/avfoundation/avasynchronouskeyvalueloading/status(of:)
url: https://developer.apple.com/documentation/avfoundation/avasynchronouskeyvalueloading/status(of:)
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# status(of:)

*Instance Method*

Returns a value that indicates the loaded status of a property.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func status<T>(of property: AVAsyncProperty<Self, T>) -> AVAsyncProperty<Self, T>.Status
```

## Parameters

- `property`: A property identifier with a status to check.

## Return Value

A status value.

## Mentioned in

- [Loading media data asynchronously](../loading-media-data-asynchronously.md)

## Discussion

A status of [`AVAsyncProperty.Status.loaded(_:)`](../avasyncproperty/status/loaded(__)~bd704b.md) provides the property value, and a status of [`AVAsyncProperty.Status.failed(_:)`](../avasyncproperty/status/failed(__)~b84328.md) provides an error that describes the failure.
