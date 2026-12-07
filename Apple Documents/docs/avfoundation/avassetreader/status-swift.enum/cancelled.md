---
title: "AVAssetReader.Status.cancelled"
path: /documentation/avfoundation/avassetreader/status-swift.enum/cancelled
url: https://developer.apple.com/documentation/avfoundation/avassetreader/status-swift.enum/cancelled
kind: case
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# AVAssetReader.Status.cancelled

*Case*

The asset reader can no longer read samples because you canceled reading.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
case cancelled
```

## See Also

### Status values

- [`AVAssetReader.Status.unknown`](unknown.md) — The asset reader is in an unknown state.
- [`AVAssetReader.Status.reading`](reading.md) — The asset reader is successfully reading samples from its asset.
- [`AVAssetReader.Status.completed`](completed.md) — The asset reader completes reading all samples within its specified time range.
- [`AVAssetReader.Status.failed`](failed.md) — The asset reader can no longer read samples from its asset because of an error.
