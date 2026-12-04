---
title: "error"
path: /documentation/avfoundation/avassetreader/error
url: https://developer.apple.com/documentation/avfoundation/avassetreader/error
kind: property
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# error

*Instance Property*

An error that describes the reason for a failure.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
var error: (any Error)? { get }
```

## Discussion

The value is `nil` if the asset reader’s status isn’t [`AVAssetReader.Status.failed`](status-swift.enum/failed.md).

This property is thread safe.

## See Also

### Configuring reading

- [`timeRange`](timerange.md) — The time range within the asset to read.
- [`status`](status-swift.property.md) — The status of reading sample buffers from the asset.
- [`AVAssetReader.Status`](status-swift.enum.md) — Values that represent the possible states of an asset reader.
