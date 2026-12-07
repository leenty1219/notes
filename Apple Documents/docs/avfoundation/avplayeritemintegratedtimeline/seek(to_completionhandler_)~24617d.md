---
title: "seek(to:completionHandler:)"
path: /documentation/avfoundation/avplayeritemintegratedtimeline/seek(to:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritemintegratedtimeline/seek(to:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# seek(to:completionHandler:)

*Instance Method*

Seeks to a particular date in the integrated time domain.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func seek(to date: Date, completionHandler: (@Sendable (Bool) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func seek(to date: Date) async -> Bool
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `date`: A date represented in the integrated time domain.
- `completionHandler`: A callback the system invokes after the seek completes. It passes a Boolean value of `true` if the playhead moved to the new date.

## See Also

### Seeking

- [`seek(to:toleranceBefore:toleranceAfter:completionHandler:)`](seek(to_tolerancebefore_toleranceafter_completionhandler_)~6c33d3.md) — Seeks to a particular time in the integrated time domain.
