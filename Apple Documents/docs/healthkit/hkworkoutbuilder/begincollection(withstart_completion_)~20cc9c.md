---
title: "beginCollection(withStart:completion:)"
path: /documentation/healthkit/hkworkoutbuilder/begincollection(withstart:completion:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/begincollection(withstart:completion:)
kind: method
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+"
---

# beginCollection(withStart:completion:)

*Instance Method*

Sets the workout’s start date and begins building the workout.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+

```swift
func beginCollection(withStart startDate: Date, completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func beginCollection(at startDate: Date) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## See Also

### Starting the workout

- [`startDate`](startdate.md) — The workout’s start date and time.
- [`elapsedTime(at:)`](elapsedtime(at_)~8e387c.md) — Calculates the duration of the workout at the specified time.
