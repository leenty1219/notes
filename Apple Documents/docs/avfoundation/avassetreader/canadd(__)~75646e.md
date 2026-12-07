---
title: "canAdd(_:)"
path: /documentation/avfoundation/avassetreader/canadd(_:)
url: https://developer.apple.com/documentation/avfoundation/avassetreader/canadd(_:)
kind: method
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# canAdd(_:)

*Instance Method*

Determines whether you can add the output to the asset reader.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
func canAdd(_ output: AVAssetReaderOutput) -> Bool
```

## Parameters

- `output`: The asset reader output to test.

## Return Value

[`true`](../../swift/true.md) if you can add the output; otherwise, [`false`](../../swift/false.md).

## Discussion

You may only add outputs that retrieve media data from the asset that you associate with the asset reader.

## See Also

### Managing outputs

- [`add(_:)`](add(__)~29d7c7.md) — Adds an output to the reader. *(deprecated)*
- [`outputs`](outputs.md) — The outputs from which you read media data.
