---
title: "CFArrayCallBacks"
path: /documentation/corefoundation/cfarraycallbacks
url: https://developer.apple.com/documentation/corefoundation/cfarraycallbacks
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFArrayCallBacks

*Structure*

Structure containing the callbacks of a CFArray.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFArrayCallBacks
```

## Topics

### Initializers

- [`init()`](cfarraycallbacks/init().md)
- [`init(version:retain:release:copyDescription:equal:)`](cfarraycallbacks/init(version_retain_release_copydescription_equal_)~47bb8d.md)

### Instance Properties

- [`copyDescription`](cfarraycallbacks/copydescription.md) — The callback used to create a descriptive string representation of each value in the collection. If `NULL`, the collection will create a simple description of each value. See [`CFArrayCopyDescriptionCallBack`](cfarraycopydescriptioncallb...
- [`equal`](cfarraycallbacks/equal.md) — The callback used to compare values in the array for equality for some operations. If `NULL`, the collection will use pointer equality to compare values in the collection. See [`CFArrayEqualCallBack`](cfarrayequalcallback.md) for a descr...
- [`release`](cfarraycallbacks/release.md) — The callback used to release values as they are removed from the collection. If `NULL`, values are not released. See [`CFArrayReleaseCallBack`](cfarrayreleasecallback.md) for a description of this callback.
- [`retain`](cfarraycallbacks/retain.md) — The callback used to retain each value as they are added to the collection. If `NULL`, values are not retained. See [`CFArrayRetainCallBack`](cfarrayretaincallback.md) for a description of this callback.
- [`version`](cfarraycallbacks/version.md) — The version number of this structure. If not one of the defined version numbers for this opaque type, the behavior is undefined. The current version of this structure is 0.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
