---
title: "method_invoke_stret"
path: /documentation/objectivec/method_invoke_stret
url: https://developer.apple.com/documentation/objectivec/method_invoke_stret
kind: func
module: Objective-C Runtime
platforms: "macOS 10.5+"
---

# method_invoke_stret

*Function*

Calls the implementation of a specified method that returns a data-structure.

**Availability:** macOS 10.5+

```occ
extern void method_invoke_stret();
```

## Parameters

- **`receiver`**: A pointer to the instance of the class that you want to invoke the method on. This value must not be `nil`.
- **`method`**: The method whose implementation you want to call.
- **`...`**: A variable argument list containing the arguments to the method.

## Discussion

Using this function to call the implementation of a method is faster than calling [`method_getImplementation(_:)`](method_getimplementation(__)~b1642e.md) and [`method_getName(_:)`](method_getname(__)~66f368.md).

## See Also

### Working with Methods

- [`method_invoke`](method_invoke.md) — Calls the implementation of a specified method.
- [`method_getName(_:)`](method_getname(__)~66f368.md) — Returns the name of a method.
- [`method_getImplementation(_:)`](method_getimplementation(__)~b1642e.md) — Returns the implementation of a method.
- [`method_getTypeEncoding(_:)`](method_gettypeencoding(__)~0b92c5.md) — Returns a string describing a method’s parameter and return types.
- [`method_copyReturnType(_:)`](method_copyreturntype(__)~6e3bc7.md) — Returns a string describing a method’s return type.
- [`method_copyArgumentType(_:_:)`](method_copyargumenttype(____)~20942f.md) — Returns a string describing a single parameter type of a method.
- [`method_getReturnType(_:_:_:)`](method_getreturntype(______)~56d9f6.md) — Returns by reference a string describing a method’s return type.
- [`method_getNumberOfArguments(_:)`](method_getnumberofarguments(__)~8a8f10.md) — Returns the number of arguments accepted by a method.
- [`method_getArgumentType(_:_:_:_:)`](method_getargumenttype(________)~c6a73c.md) — Returns by reference a string describing a single parameter type of a method.
- [`method_getDescription(_:)`](method_getdescription(__)~85ac5c.md) — Returns a method description structure for a specified method. *(deprecated)*
- [`method_setImplementation(_:_:)`](method_setimplementation(____)~12b2de.md) — Sets the implementation of a method.
- [`method_exchangeImplementations(_:_:)`](method_exchangeimplementations(____)~e435df.md) — Exchanges the implementations of two methods.
