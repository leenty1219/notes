---
title: "objc_constructInstance"
path: /documentation/objectivec/objc_constructinstance
url: https://developer.apple.com/documentation/objectivec/objc_constructinstance
kind: func
module: Objective-C Runtime
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# objc_constructInstance

*Function*

Creates an instance of a class at the specified location.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
extern idobjc_constructInstance(Class cls, void *bytes);
```

## Parameters

- `cls`: The class that you want to allocate an instance of.
- `bytes`: The location at which to allocate an instance of the `cls` class. `bytes` must point to at least `class_getInstanceSize(cls)` bytes of well-aligned, zero-filled memory.

## Return Value

An instance of the class `cls` at `bytes`, if successful; otherwise `nil` (for example, if `cls` or `bytes` are themselves `nil`).

## See Also

### Instantiating Classes

- [`class_createInstance(_:_:)`](class_createinstance(____)~dd0df4.md) — Creates an instance of a class, allocating memory for the class in the default malloc memory zone.
- [`objc_destructInstance`](objc_destructinstance.md) — Destroys an instance of a class without freeing memory and removes any of its associated references.
