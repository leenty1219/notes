---
title: "hasMediaCharacteristic(_:)"
path: /documentation/avfoundation/avassettrack/hasmediacharacteristic(_:)
url: https://developer.apple.com/documentation/avfoundation/avassettrack/hasmediacharacteristic(_:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 9.0)"
---

# hasMediaCharacteristic(_:)

*Instance Method*

Returns a Boolean value that indicates whether the track references media with the specified media characteristic.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 9.0)

```swift
func hasMediaCharacteristic(_ mediaCharacteristic: AVMediaCharacteristic) -> Bool
```

## Parameters

- `mediaCharacteristic`: The media characteristic of interest.

## Return Value

[`true`](../../swift/true.md) if the track references media with the specified characteristic, otherwise [`false`](../../swift/false.md).
