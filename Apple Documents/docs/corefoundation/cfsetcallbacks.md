---
title: "CFSetCallBacks"
path: /documentation/corefoundation/cfsetcallbacks
url: https://developer.apple.com/documentation/corefoundation/cfsetcallbacks
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSetCallBacks

*Structure*

This structure contains the callbacks used to retain, release, describe, and compare the values of a CFSet object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFSetCallBacks
```

## Topics

### Initializers

- [`init()`](cfsetcallbacks/init().md)
- [`init(version:retain:release:copyDescription:equal:hash:)`](cfsetcallbacks/init(version_retain_release_copydescription_equal_hash_)~06703c.md)

### Instance Properties

- [`copyDescription`](cfsetcallbacks/copydescription.md) — The callback used to create a descriptive string representation of each value in the collection. If `NULL`, the collection will create a simple description of each value. See [`CFSetCopyDescriptionCallBack`](cfsetcopydescriptioncallback....
- [`equal`](cfsetcallbacks/equal.md) — The callback used to compare values in the collection for equality for some operations. If `NULL`, the collection will use pointer equality to compare values in the collection. See [`CFSetEqualCallBack`](cfsetequalcallback.md) for a desc...
- [`hash`](cfsetcallbacks/hash.md) — The callback used to compute a hash code for values in a collection. If `NULL`, the collection computes a hash code by converting the pointer value to an integer. See [`CFSetHashCallBack`](cfsethashcallback.md) for a description of this ...
- [`release`](cfsetcallbacks/release.md) — The callback used to release values as they are removed from the collection. If `NULL`, values are not released. See [`CFSetReleaseCallBack`](cfsetreleasecallback.md) for a description of this callback.
- [`retain`](cfsetcallbacks/retain.md) — The callback used to retain each value as they are added to the collection. If `NULL`, values are not retained. See [`CFSetRetainCallBack`](cfsetretaincallback.md) for a descriptions of this function’s parameters.
- [`version`](cfsetcallbacks/version.md) — The version number of this structure. If not one of the defined version numbers for this opaque type, the behavior is undefined. The current version of this structure is `0`.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
