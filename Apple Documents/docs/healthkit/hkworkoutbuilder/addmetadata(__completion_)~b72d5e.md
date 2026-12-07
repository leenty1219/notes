---
title: "addMetadata(_:completion:)"
path: /documentation/healthkit/hkworkoutbuilder/addmetadata(_:completion:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/addmetadata(_:completion:)
kind: method
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+"
---

# addMetadata(_:completion:)

*Instance Method*

Adds metadata to be saved with the workout.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+

```swift
func addMetadata(_ metadata: [String : Any], completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func addMetadata(_ metadata: [String : Any]) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## See Also

### Adding metadata to the workout

- [`metadata`](metadata.md) — The metadata the builder saves with the workout.
