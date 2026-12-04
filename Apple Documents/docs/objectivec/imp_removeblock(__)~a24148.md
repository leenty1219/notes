---
title: "imp_removeBlock(_:)"
path: /documentation/objectivec/imp_removeblock(_:)
url: https://developer.apple.com/documentation/objectivec/imp_removeblock(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# imp_removeBlock(_:)

*Function*

Disassociates a block from an `IMP` that was created using [`imp_implementationWithBlock(_:)`](imp_implementationwithblock(__)~662c36.md), and releases the copy of the block that was created.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func imp_removeBlock(_ anImp: IMP) -> Bool
```

## Parameters

- `anImp`: An [`IMP`](imp.md) that was created using the [`imp_implementationWithBlock(_:)`](imp_implementationwithblock(__)~662c36.md) function.

## Return Value

[`YES`](yes.md) if the block was released successfully; otherwise, [`NO`](no.md) (for example, the function returns [`NO`](no.md) if the block was not used to create `anImp` previously).

## See Also

### Using Objective-C Language Features

- [`objc_enumerationMutation(_:)`](objc_enumerationmutation(__)~569d3a.md) — Inserted by the compiler when a mutation is detected during a foreach iteration.
- [`objc_setEnumerationMutationHandler(_:)`](objc_setenumerationmutationhandler(__)~cd6f01.md) — Sets the current mutation handler.
- [`imp_implementationWithBlock(_:)`](imp_implementationwithblock(__)~662c36.md) — Creates a pointer to a function that calls the specified block when the method is called.
- [`imp_getBlock(_:)`](imp_getblock(__)~73526b.md) — Returns the block associated with an `IMP` that was created using [`imp_implementationWithBlock(_:)`](imp_implementationwithblock(__)~662c36.md).
- [`objc_loadWeak(_:)`](objc_loadweak(__)~0b12cb.md) — Loads the object referenced by a weak pointer and returns it.
- [`objc_storeWeak(_:_:)`](objc_storeweak(____)~489d2e.md) — Stores a new value in a `__weak` variable.
