---
title: "NSPointerFunctions.Options"
path: /documentation/foundation/nspointerfunctions/options
url: https://developer.apple.com/documentation/foundation/nspointerfunctions/options
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSPointerFunctions.Options

*Structure*

Defines the memory and personality options for an `NSPointerFunctions` object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct Options
```

## Overview

When specifying a value, you can use only one of the options listed in Memory Options,  only one of the options listed in Personality Options, and any number of other options.

## Topics

### Memory Options

- [`machVirtualMemory`](options/machvirtualmemory.md) — Use Mach memory.
- [`mallocMemory`](options/mallocmemory.md) — Use `free()` on removal, `calloc()` on copy in.
- [`opaqueMemory`](options/opaquememory.md) — Take no action when pointers are deleted.
- [`strongMemory`](options/strongmemory.md) — Use strong write-barriers to backing store; use garbage-collected memory on copy-in.
- [`weakMemory`](options/weakmemory.md) — Uses weak read and write barriers appropriate for ARC or GC. Using NSPointerFunctionsWeakMemory object references will turn to `NULL` on last release.
- [`NSMapTableStrongMemory`](../nsmaptablestrongmemory.md) — Equivalent to [`strongMemory`](options/strongmemory.md).
- [`NSMapTableWeakMemory`](../nsmaptableweakmemory.md) — Equivalent to [`weakMemory`](options/weakmemory.md).

### Personality Options

- [`cStringPersonality`](options/cstringpersonality.md) — Use a string hash and `strcmp`; C-string ‘`%s`’ style description.
- [`integerPersonality`](options/integerpersonality.md) — Use unshifted value as hash and equality.
- [`objectPersonality`](options/objectpersonality.md) — Use `hash` and `isEqual` methods for hashing and equality comparisons, use the `description` method for a description.
- [`objectPointerPersonality`](options/objectpointerpersonality.md) — Use shifted pointer for the hash value and direct comparison to determine equality; use the `description` method for a description.
- [`opaquePersonality`](options/opaquepersonality.md) — Use shifted pointer for the hash value and direct comparison to determine equality.
- [`structPersonality`](options/structpersonality.md) — Use a memory hash and `memcmp` (using a size function that you must set—see [`sizeFunction`](sizefunction.md)).
- [`NSMapTableObjectPointerPersonality`](../nsmaptableobjectpointerpersonality.md) — Equivalent to [`objectPointerPersonality`](options/objectpointerpersonality.md).

### Copy Option

- [`copyIn`](options/copyin.md) — Use the memory acquire function to allocate and copy items on input (see [`acquireFunction`](acquirefunction.md)).
- [`NSMapTableCopyIn`](../nsmaptablecopyin.md) — Equivalent to [`copyIn`](options/copyin.md).

### Initializers

- [`init(rawValue:)`](options/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.
