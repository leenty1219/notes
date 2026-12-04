---
title: "objc_enumerationMutation(_:)"
path: /documentation/objectivec/objc_enumerationmutation(_:)
url: https://developer.apple.com/documentation/objectivec/objc_enumerationmutation(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# objc_enumerationMutation(_:)

*Function*

Inserted by the compiler when a mutation is detected during a foreach iteration.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func objc_enumerationMutation(_ obj: Any)
```

## Parameters

- `obj`: The object being mutated.

## Discussion

The compiler inserts this function when it detects that an object is mutated during a foreach iteration. The function is called when a mutation occurs, and the enumeration mutation handler is enacted if it is set up (via the [`objc_setEnumerationMutationHandler(_:)`](objc_setenumerationmutationhandler(__)~cd6f01.md) function). If the handler is not set up, a fatal error occurs.

## See Also

### Using Objective-C Language Features

- [`objc_setEnumerationMutationHandler(_:)`](objc_setenumerationmutationhandler(__)~cd6f01.md) — Sets the current mutation handler.
- [`imp_implementationWithBlock(_:)`](imp_implementationwithblock(__)~662c36.md) — Creates a pointer to a function that calls the specified block when the method is called.
- [`imp_getBlock(_:)`](imp_getblock(__)~73526b.md) — Returns the block associated with an `IMP` that was created using [`imp_implementationWithBlock(_:)`](imp_implementationwithblock(__)~662c36.md).
- [`imp_removeBlock(_:)`](imp_removeblock(__)~a24148.md) — Disassociates a block from an `IMP` that was created using [`imp_implementationWithBlock(_:)`](imp_implementationwithblock(__)~662c36.md), and releases the copy of the block that was created.
- [`objc_loadWeak(_:)`](objc_loadweak(__)~0b12cb.md) — Loads the object referenced by a weak pointer and returns it.
- [`objc_storeWeak(_:_:)`](objc_storeweak(____)~489d2e.md) — Stores a new value in a `__weak` variable.
