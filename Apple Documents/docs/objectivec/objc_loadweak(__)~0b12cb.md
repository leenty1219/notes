---
title: "objc_loadWeak(_:)"
path: /documentation/objectivec/objc_loadweak(_:)
url: https://developer.apple.com/documentation/objectivec/objc_loadweak(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# objc_loadWeak(_:)

*Function*

Loads the object referenced by a weak pointer and returns it.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func objc_loadWeak(_ location: AutoreleasingUnsafeMutablePointer<AnyObject?>) -> Any?
```

## Parameters

- `location`: The address of the weak pointer.

## Return Value

The object pointed to by `location`, or `nil` if `location` is `nil`.

## Discussion

This function loads the object referenced by a weak pointer and returns it after retaining and autoreleasing the object. As a result, the object stays alive long enough for the caller to use it. This function is typically used anywhere a `__weak` variable is used in an expression.

## See Also

### Using Objective-C Language Features

- [`objc_enumerationMutation(_:)`](objc_enumerationmutation(__)~569d3a.md) — Inserted by the compiler when a mutation is detected during a foreach iteration.
- [`objc_setEnumerationMutationHandler(_:)`](objc_setenumerationmutationhandler(__)~cd6f01.md) — Sets the current mutation handler.
- [`imp_implementationWithBlock(_:)`](imp_implementationwithblock(__)~662c36.md) — Creates a pointer to a function that calls the specified block when the method is called.
- [`imp_getBlock(_:)`](imp_getblock(__)~73526b.md) — Returns the block associated with an `IMP` that was created using [`imp_implementationWithBlock(_:)`](imp_implementationwithblock(__)~662c36.md).
- [`imp_removeBlock(_:)`](imp_removeblock(__)~a24148.md) — Disassociates a block from an `IMP` that was created using [`imp_implementationWithBlock(_:)`](imp_implementationwithblock(__)~662c36.md), and releases the copy of the block that was created.
- [`objc_storeWeak(_:_:)`](objc_storeweak(____)~489d2e.md) — Stores a new value in a `__weak` variable.
