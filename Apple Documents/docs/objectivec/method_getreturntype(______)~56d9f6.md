---
title: "method_getReturnType(_:_:_:)"
path: /documentation/objectivec/method_getreturntype(_:_:_:)
url: https://developer.apple.com/documentation/objectivec/method_getreturntype(_:_:_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# method_getReturnType(_:_:_:)

*Function*

Returns by reference a string describing a method’s return type.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func method_getReturnType(_ m: Method, _ dst: UnsafeMutablePointer<CChar>, _ dst_len: Int)
```

## Discussion

The method’s return type string is copied to `dst`. `dst` is filled as if `strncpy(dst, parameter_type, dst_len)` were called.

## See Also

### Working with Methods

- [`method_getName(_:)`](method_getname(__)~66f368.md) — Returns the name of a method.
- [`method_getImplementation(_:)`](method_getimplementation(__)~b1642e.md) — Returns the implementation of a method.
- [`method_getTypeEncoding(_:)`](method_gettypeencoding(__)~0b92c5.md) — Returns a string describing a method’s parameter and return types.
- [`method_copyReturnType(_:)`](method_copyreturntype(__)~6e3bc7.md) — Returns a string describing a method’s return type.
- [`method_copyArgumentType(_:_:)`](method_copyargumenttype(____)~20942f.md) — Returns a string describing a single parameter type of a method.
- [`method_getNumberOfArguments(_:)`](method_getnumberofarguments(__)~8a8f10.md) — Returns the number of arguments accepted by a method.
- [`method_getArgumentType(_:_:_:_:)`](method_getargumenttype(________)~c6a73c.md) — Returns by reference a string describing a single parameter type of a method.
- [`method_getDescription(_:)`](method_getdescription(__)~85ac5c.md) — Returns a method description structure for a specified method. *(deprecated)*
- [`method_setImplementation(_:_:)`](method_setimplementation(____)~12b2de.md) — Sets the implementation of a method.
- [`method_exchangeImplementations(_:_:)`](method_exchangeimplementations(____)~e435df.md) — Exchanges the implementations of two methods.
