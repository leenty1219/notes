---
title: "AVAssetReader.Status.failed"
path: /documentation/avfoundation/avassetreader/status-swift.enum/failed
url: https://developer.apple.com/documentation/avfoundation/avassetreader/status-swift.enum/failed
kind: case
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# AVAssetReader.Status.failed

*Case*

The asset reader can no longer read samples from its asset because of an error.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
case failed
```

## Discussion

Query the asset reader’s [`error`](../error.md) property to determine the reason for the failure.

## See Also

### Status values

- [`AVAssetReader.Status.unknown`](unknown.md) — The asset reader is in an unknown state.
- [`AVAssetReader.Status.reading`](reading.md) — The asset reader is successfully reading samples from its asset.
- [`AVAssetReader.Status.completed`](completed.md) — The asset reader completes reading all samples within its specified time range.
- [`AVAssetReader.Status.cancelled`](cancelled.md) — The asset reader can no longer read samples because you canceled reading.
