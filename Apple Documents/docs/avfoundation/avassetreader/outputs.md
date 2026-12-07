---
title: "outputs"
path: /documentation/avfoundation/avassetreader/outputs
url: https://developer.apple.com/documentation/avfoundation/avassetreader/outputs
kind: property
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# outputs

*Instance Property*

The outputs from which you read media data.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
var outputs: [AVAssetReaderOutput] { get }
```

## Discussion

The array contains the concrete instances of [`AVAssetReaderOutput`](../avassetreaderoutput.md) that you associate with the reader.

## See Also

### Managing outputs

- [`canAdd(_:)`](canadd(__)~75646e.md) — Determines whether you can add the output to the asset reader.
- [`add(_:)`](add(__)~29d7c7.md) — Adds an output to the reader. *(deprecated)*
