---
title: "CFDictionaryKeyCallBacks"
path: /documentation/corefoundation/cfdictionarykeycallbacks
url: https://developer.apple.com/documentation/corefoundation/cfdictionarykeycallbacks
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDictionaryKeyCallBacks

*Structure*

This structure contains the callbacks used to retain, release, describe, and compare the keys in a dictionary.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFDictionaryKeyCallBacks
```

## Topics

### Initializers

- [`init()`](cfdictionarykeycallbacks/init().md)
- [`init(version:retain:release:copyDescription:equal:hash:)`](cfdictionarykeycallbacks/init(version_retain_release_copydescription_equal_hash_)~06703c.md)

### Instance Properties

- [`copyDescription`](cfdictionarykeycallbacks/copydescription.md) — The callback used to create a descriptive string representation of each key in the dictionary. If `NULL`, the collection will create a simple description of each key. See [`CFDictionaryCopyDescriptionCallBack`](cfdictionarycopydescriptio...
- [`equal`](cfdictionarykeycallbacks/equal.md) — The callback used to compare keys in the dictionary for equality. If `NULL`, the collection will use pointer equality to compare keys in the collection. See [`CFDictionaryEqualCallBack`](cfdictionaryequalcallback.md) for a description of...
- [`hash`](cfdictionarykeycallbacks/hash.md) — The callback used to compute a hash code for keys as they are used to access, add, or remove values in the dictionary. If `NULL`, the collection computes a hash code by converting the pointer value to an integer. See [`CFDictionaryHashCa...
- [`release`](cfdictionarykeycallbacks/release.md) — The callback used to release keys as they are removed from the dictionary. If `NULL`, keys are not released. See [`CFDictionaryReleaseCallBack`](cfdictionaryreleasecallback.md) for a description of this callback.
- [`retain`](cfdictionarykeycallbacks/retain.md) — The callback used to retain each key as they are added to the collection. This callback returns the value to use as the key in the dictionary, which is usually the value parameter passed to this callback, but may be a different value if ...
- [`version`](cfdictionarykeycallbacks/version.md) — The version number of this structure. If not one of the defined version numbers for this opaque type, the behavior is undefined. The current version of this structure is 0.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Data Types

- [`CFDictionaryValueCallBacks`](cfdictionaryvaluecallbacks.md) — This structure contains the callbacks used to retain, release, describe, and compare the values in a dictionary.
