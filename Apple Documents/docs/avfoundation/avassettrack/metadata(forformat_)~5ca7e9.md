---
title: "metadata(forFormat:)"
path: /documentation/avfoundation/avassettrack/metadata(forformat:)
url: https://developer.apple.com/documentation/avfoundation/avassettrack/metadata(forformat:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)"
---

# metadata(forFormat:)

*Instance Method*

Returns metadata items that a track contains for the specified format.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)

```swift
func metadata(forFormat format: AVMetadataFormat) -> [AVMetadataItem]
```

## Parameters

- `format`: The format of the metadata items to retrieve.

## Return Value

An array of metadata items matching the specified format, or an empty array if none are found.

## Discussion

Apple discourages the use of this method in iOS 15, tvOS 15, and macOS 12 or later. Load track metadata asynchronously using [`loadMetadata(for:completionHandler:)`](loadmetadata(for_completionhandler_)~44ee51.md) instead.

You can call this method without blocking the current thread after you’ve loaded the [`availableMetadataFormats`](availablemetadataformats.md) property.
