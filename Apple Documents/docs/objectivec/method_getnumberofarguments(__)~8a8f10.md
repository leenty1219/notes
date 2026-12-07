---
title: "method_getNumberOfArguments(_:)"
path: /documentation/objectivec/method_getnumberofarguments(_:)
url: https://developer.apple.com/documentation/objectivec/method_getnumberofarguments(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# method_getNumberOfArguments(_:)

*Function*

Returns the number of arguments accepted by a method.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func method_getNumberOfArguments(_ m: Method) -> UInt32
```

## Parameters

- `m`: A pointer to a [`Method`](method.md) data structure. Pass the method in question.

## Return Value

An integer containing the number of arguments accepted by the given method.

## See Also

### Working with Methods

- [`method_getName(_:)`](method_getname(__)~66f368.md) — Returns the name of a method.
- [`method_getImplementation(_:)`](method_getimplementation(__)~b1642e.md) — Returns the implementation of a method.
- [`method_getTypeEncoding(_:)`](method_gettypeencoding(__)~0b92c5.md) — Returns a string describing a method’s parameter and return types.
- [`method_copyReturnType(_:)`](method_copyreturntype(__)~6e3bc7.md) — Returns a string describing a method’s return type.
- [`method_copyArgumentType(_:_:)`](method_copyargumenttype(____)~20942f.md) — Returns a string describing a single parameter type of a method.
- [`method_getReturnType(_:_:_:)`](method_getreturntype(______)~56d9f6.md) — Returns by reference a string describing a method’s return type.
- [`method_getArgumentType(_:_:_:_:)`](method_getargumenttype(________)~c6a73c.md) — Returns by reference a string describing a single parameter type of a method.
- [`method_getDescription(_:)`](method_getdescription(__)~85ac5c.md) — Returns a method description structure for a specified method. *(deprecated)*
- [`method_setImplementation(_:_:)`](method_setimplementation(____)~12b2de.md) — Sets the implementation of a method.
- [`method_exchangeImplementations(_:_:)`](method_exchangeimplementations(____)~e435df.md) — Exchanges the implementations of two methods.
