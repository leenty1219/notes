---
title: "add(_:)"
path: /documentation/avfoundation/avassetreader/add(_:)
url: https://developer.apple.com/documentation/avfoundation/avassetreader/add(_:)
kind: method
module: AVFoundation
platforms: "iOS 4.1+ (deprecated 27.0), iPadOS 4.1+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# add(_:)

*Instance Method*

Adds an output to the reader.

**Availability:** iOS 4.1+ (deprecated 27.0), iPadOS 4.1+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func add(_ output: AVAssetReaderOutput)
```

## Parameters

- `output`: The asset reader output to add.

## Discussion

Add outputs to read from one or more tracks of an asset. You can only add outputs that retrieve media data from the asset that you associate with the asset reader.

You can’t add an output after you start reading.

## See Also

### Managing outputs

- [`canAdd(_:)`](canadd(__)~75646e.md) — Determines whether you can add the output to the asset reader.
- [`outputs`](outputs.md) — The outputs from which you read media data.
