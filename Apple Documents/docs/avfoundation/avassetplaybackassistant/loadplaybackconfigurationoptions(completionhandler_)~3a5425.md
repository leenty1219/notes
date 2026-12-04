---
title: "loadPlaybackConfigurationOptions(completionHandler:)"
path: /documentation/avfoundation/avassetplaybackassistant/loadplaybackconfigurationoptions(completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avassetplaybackassistant/loadplaybackconfigurationoptions(completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# loadPlaybackConfigurationOptions(completionHandler:)

*Instance Method*

Loads playback configuration options for an asset.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func loadPlaybackConfigurationOptions(completionHandler: @escaping @Sendable ([AVAssetPlaybackConfigurationOption]) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
var playbackConfigurationOptions: [AVAssetPlaybackConfigurationOption] { get async }
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `completionHandler`: A callback the system invokes with an array of [`AVAssetPlaybackConfigurationOption`](../avassetplaybackconfigurationoption.md) values that describe capabilities of the asset.
