---
title: "objc_setEnumerationMutationHandler(_:)"
path: /documentation/objectivec/objc_setenumerationmutationhandler(_:)
url: https://developer.apple.com/documentation/objectivec/objc_setenumerationmutationhandler(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# objc_setEnumerationMutationHandler(_:)

*Function*

Sets the current mutation handler.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func objc_setEnumerationMutationHandler(_ handler: ((Any) -> Void)?)
```

## Parameters

- `handler`: A function pointer to the new mutation handler.

## See Also

### Using Objective-C Language Features

- [`objc_enumerationMutation(_:)`](objc_enumerationmutation(__)~569d3a.md) — Inserted by the compiler when a mutation is detected during a foreach iteration.
- [`imp_implementationWithBlock(_:)`](imp_implementationwithblock(__)~662c36.md) — Creates a pointer to a function that calls the specified block when the method is called.
- [`imp_getBlock(_:)`](imp_getblock(__)~73526b.md) — Returns the block associated with an `IMP` that was created using [`imp_implementationWithBlock(_:)`](imp_implementationwithblock(__)~662c36.md).
- [`imp_removeBlock(_:)`](imp_removeblock(__)~a24148.md) — Disassociates a block from an `IMP` that was created using [`imp_implementationWithBlock(_:)`](imp_implementationwithblock(__)~662c36.md), and releases the copy of the block that was created.
- [`objc_loadWeak(_:)`](objc_loadweak(__)~0b12cb.md) — Loads the object referenced by a weak pointer and returns it.
- [`objc_storeWeak(_:_:)`](objc_storeweak(____)~489d2e.md) — Stores a new value in a `__weak` variable.
