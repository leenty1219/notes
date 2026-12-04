---
title: "resolveInstanceMethod(_:)"
path: /documentation/objectivec/nsobject-swift.class/resolveinstancemethod(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/resolveinstancemethod(_:)
kind: method
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# resolveInstanceMethod(_:)

*Type Method*

Dynamically provides an implementation for a given selector for an instance method.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class func resolveInstanceMethod(_ sel: Selector!) -> Bool
```

## Parameters

- `sel`: The name of a selector to resolve.

## Return Value

[`YES`](../yes.md) if the method was found and added to the receiver, otherwise [`NO`](../no.md).

## Discussion

This method and [`resolveClassMethod(_:)`](resolveclassmethod(__)~ec0e53.md) allow you to dynamically provide an implementation for a given selector.

An Objective-C method is simply a C function that take at least two arguments—`self` and `_cmd`. Using the [`class_addMethod(_:_:_:_:)`](../class_addmethod(________)~518cc9.md) function, you can add a function to a class as a method. Given the following function:

```objc
void dynamicMethodIMP(id self, SEL _cmd)
{
    // implementation ....
}
```

you can use `resolveInstanceMethod:` to dynamically add it to a class as a method (called `resolveThisMethodDynamically`) like this:

```objc
+ (BOOL) resolveInstanceMethod:(SEL)aSEL
{
    if (aSEL == @selector(resolveThisMethodDynamically))
    {
          class_addMethod([self class], aSEL, (IMP) dynamicMethodIMP, "v@:");
          return YES;
    }
    return [super resolveInstanceMethod:aSel];
}
```

### Special Considerations

This method is called before the Objective-C forwarding mechanism is invoked. If [`responds(to:)`](../nsobjectprotocol/responds(to_)~cadf98.md) or [`instancesRespond(to:)`](instancesrespond(to_)~58d43d.md) is invoked, the dynamic method resolver is given the opportunity to provide an `IMP` for the given selector first.

## See Also

### Dynamically Resolving Methods

- [`resolveClassMethod(_:)`](resolveclassmethod(__)~ec0e53.md) — Dynamically provides an implementation for a given selector for a class method.
