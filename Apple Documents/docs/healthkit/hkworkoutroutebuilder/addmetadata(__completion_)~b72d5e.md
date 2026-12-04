---
title: "addMetadata(_:completion:)"
path: /documentation/healthkit/hkworkoutroutebuilder/addmetadata(_:completion:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutroutebuilder/addmetadata(_:completion:)
kind: method
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# addMetadata(_:completion:)

*Instance Method*

Adds metadata to the builder.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
func addMetadata(_ metadata: [String : Any], completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func addMetadata(_ metadata: [String : Any]) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## See Also

### Building the route

- [`finishRoute(with:metadata:completion:)`](finishroute(with_metadata_completion_)~74df6b.md) — Creates, saves, and associates the route with the provided workout.
- [`insertRouteData(_:completion:)`](insertroutedata(__completion_)~421912.md) — Adds route data to the builder.
