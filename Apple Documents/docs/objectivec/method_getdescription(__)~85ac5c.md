---
title: "method_getDescription(_:)"
path: /documentation/objectivec/method_getdescription(_:)
url: https://developer.apple.com/documentation/objectivec/method_getdescription(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+ (deprecated 15.0), iPadOS 2.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.5+ (deprecated 11.0), tvOS 9.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 8.0)"
---

# method_getDescription(_:)

*Function*

Returns a method description structure for a specified method.

**Availability:** iOS 2.0+ (deprecated 15.0), iPadOS 2.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.5+ (deprecated 11.0), tvOS 9.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 8.0)

```swift
func method_getDescription(_ m: Method) -> UnsafeMutablePointer<objc_method_description>
```

## Parameters

- `m`: The method you want to inquire about.

## Return Value

An `objc_method_description` structure that describes the method specified by `m`.

## See Also

### Working with Methods

- [`method_getName(_:)`](method_getname(__)~66f368.md) — Returns the name of a method.
- [`method_getImplementation(_:)`](method_getimplementation(__)~b1642e.md) — Returns the implementation of a method.
- [`method_getTypeEncoding(_:)`](method_gettypeencoding(__)~0b92c5.md) — Returns a string describing a method’s parameter and return types.
- [`method_copyReturnType(_:)`](method_copyreturntype(__)~6e3bc7.md) — Returns a string describing a method’s return type.
- [`method_copyArgumentType(_:_:)`](method_copyargumenttype(____)~20942f.md) — Returns a string describing a single parameter type of a method.
- [`method_getReturnType(_:_:_:)`](method_getreturntype(______)~56d9f6.md) — Returns by reference a string describing a method’s return type.
- [`method_getNumberOfArguments(_:)`](method_getnumberofarguments(__)~8a8f10.md) — Returns the number of arguments accepted by a method.
- [`method_getArgumentType(_:_:_:_:)`](method_getargumenttype(________)~c6a73c.md) — Returns by reference a string describing a single parameter type of a method.
- [`method_setImplementation(_:_:)`](method_setimplementation(____)~12b2de.md) — Sets the implementation of a method.
- [`method_exchangeImplementations(_:_:)`](method_exchangeimplementations(____)~e435df.md) — Exchanges the implementations of two methods.
