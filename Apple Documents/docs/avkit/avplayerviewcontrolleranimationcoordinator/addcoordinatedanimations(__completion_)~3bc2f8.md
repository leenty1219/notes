---
title: "addCoordinatedAnimations(_:completion:)"
path: /documentation/avkit/avplayerviewcontrolleranimationcoordinator/addcoordinatedanimations(_:completion:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrolleranimationcoordinator/addcoordinatedanimations(_:completion:)
kind: method
module: AVKit
platforms: "tvOS 11.0+"
---

# addCoordinatedAnimations(_:completion:)

*Instance Method*

Adds animations to perform alongside the playback controls’ visibility animation.

**Availability:** tvOS 11.0+

```swift
func addCoordinatedAnimations(_ animations: (() -> Void)?, completion: (@Sendable (Bool) -> Void)? = nil)
```
*Platforms: tvOS*

```swift
func addCoordinatedAnimations(_ animations: (() -> Void)?) async -> Bool
```
*Platforms: tvOS*

## Parameters

- `animations`: The animations to execute.
- `completion`: A closure to execute after the main animation completes. The system runs the specified animations in the same animation context as the main animation.
