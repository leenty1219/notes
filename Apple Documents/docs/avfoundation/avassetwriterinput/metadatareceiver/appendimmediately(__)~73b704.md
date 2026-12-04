---
title: "appendImmediately(_:)"
path: /documentation/avfoundation/avassetwriterinput/metadatareceiver/appendimmediately(_:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/metadatareceiver/appendimmediately(_:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# appendImmediately(_:)

*Instance Method*

Appends the timed metadata group synchronously if the input is ready for more media data.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func appendImmediately(_ timedMetadataGroup: AVTimedMetadataGroup) throws -> Bool
```

## Parameters

- `timedMetadataGroup`: The timed metadata group to be appended

## Return Value

Returns true if the append was successful, false if the input was not ready for more media data.

## Discussion

> **Throws**
>
> An error if the underlying writer failed.

## See Also

### Appending metadata

- [`append(_:)`](append(__)~1fd0af.md) — Suspends until the input is ready for more media data, then appends the timed metadata group.
- [`finish()`](finish().md) — Indicates to the AVAssetWriter that no more buffers will be appended to this receiver.
