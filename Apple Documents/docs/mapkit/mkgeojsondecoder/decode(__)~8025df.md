---
title: "decode(_:)"
path: /documentation/mapkit/mkgeojsondecoder/decode(_:)
url: https://developer.apple.com/documentation/mapkit/mkgeojsondecoder/decode(_:)
kind: method
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# decode(_:)

*Instance Method*

Decodes the provided data into native MapKit types that a map can display.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func decode(_ data: Data) throws -> [any MKGeoJSONObject]
```

## Parameters

- `data`: An [`NSData`](../../foundation/nsdata.md) object that contains the JSON to decode.

## Return Value

An array of [`MKGeoJSONObject`](../mkgeojsonobject.md) objects, or an error if the decoder encounters an issue.
