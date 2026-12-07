---
title: "add(_:completion:)"
path: /documentation/healthkit/hkworkoutbuilder/add(_:completion:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/add(_:completion:)
kind: method
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+"
---

# add(_:completion:)

*Instance Method*

Adds a sample to be associated with the workout.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+

```swift
func add(_ samples: [HKSample], completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func addSamples(_ samples: [HKSample]) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## Mentioned in

- [Running workout sessions](../running-workout-sessions.md)

## See Also

### Associating samples with the workout

- [`seriesBuilder(for:)`](seriesbuilder(for_)~e1ef5a.md) — Returns the series builder for the specified type, creating a new builder, if necessary.
- [`statistics(for:)`](statistics(for_)~e7f2b2.md) — Returns the statistics calculated for matching samples added to the workout.
