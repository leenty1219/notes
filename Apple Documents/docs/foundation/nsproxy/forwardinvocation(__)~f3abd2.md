---
title: "forwardInvocation(_:)"
path: /documentation/foundation/nsproxy/forwardinvocation(_:)
url: https://developer.apple.com/documentation/foundation/nsproxy/forwardinvocation(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# forwardInvocation(_:)

*Instance Method*

Passes a given invocation to the real object the proxy represents.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func forwardInvocation(_ invocation: NSInvocation)
```

## Parameters

- `invocation`: The invocation to forward.

## Discussion

`NSProxy`’s implementation merely raises `NSInvalidArgumentException`. Override this method in your subclass to handle `invocation` appropriately, at the very least by setting its return value.

For example, if your proxy merely forwards messages to an instance variable named `realObject`, it can implement [`forwardInvocation(_:)`](forwardinvocation(__)~f3abd2.md) like this:

```objc
- (void)forwardInvocation:(NSInvocation *)anInvocation
{
    [anInvocation setTarget:realObject];
    [anInvocation invoke];
    return;
}
```
