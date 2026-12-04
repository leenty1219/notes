---
title: "CKSyncEngineStateSerialization"
path: /documentation/cloudkit/cksyncenginestateserialization
url: https://developer.apple.com/documentation/cloudkit/cksyncenginestateserialization
kind: class
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CKSyncEngineStateSerialization

*Class*

An opaque object that contains the serialized representation of a sync engine’s current state.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@interface CKSyncEngineStateSerialization : NSObject
```

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Accessing the state

- [`stateSerialization`](cksyncenginestateupdateevent/stateserialization.md) — The current state of the sync engine.
