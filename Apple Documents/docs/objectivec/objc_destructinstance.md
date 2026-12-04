---
title: "objc_destructInstance"
path: /documentation/objectivec/objc_destructinstance
url: https://developer.apple.com/documentation/objectivec/objc_destructinstance
kind: func
module: Objective-C Runtime
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# objc_destructInstance

*Function*

Destroys an instance of a class without freeing memory and removes any of its associated references.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
extern void *objc_destructInstance(id obj);
```

## Discussion

This method does nothing if `obj` is `nil`.

> **Important**
>
>  The garbage collector does not call this function. As a result, if you edit this function, you should also edit finalize. That said, Core Foundation and other clients do call this function under garbage collection.

## See Also

### Instantiating Classes

- [`class_createInstance(_:_:)`](class_createinstance(____)~dd0df4.md) — Creates an instance of a class, allocating memory for the class in the default malloc memory zone.
- [`objc_constructInstance`](objc_constructinstance.md) — Creates an instance of a class at the specified location.
