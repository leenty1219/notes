---
title: "init(identifiers:)"
path: /documentation/avfoundation/avplayeritemmetadataoutput/init(identifiers:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritemmetadataoutput/init(identifiers:)
kind: init
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# init(identifiers:)

*Initializer*

Creates an instance of AVPlayerItemMetadataOutput.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
init(identifiers: [String]?)
```

## Parameters

- `identifiers`: A array of metadata identifiers indicating the metadata items that the output should provide.

## Return Value

An AVPlayerItemMetadataOutput instance.

## Discussion

Pass `nil` to receive all of the timed metadata from all enabled `AVPlayerItemTracks` that carry timed metadata.
