---
title: "initWithInvocation:"
path: /documentation/foundation/nsinvocationoperation/initwithinvocation:
url: https://developer.apple.com/documentation/foundation/nsinvocationoperation/initwithinvocation:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# initWithInvocation:

*Instance Method*

Returns an `NSInvocationOperation` object initialized with the specified invocation object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
- (instancetype) initWithInvocation:(NSInvocation *) inv;
```

## Parameters

- `inv`: The invocation object identifying the target object, selector, and parameter objects.

## Return Value

An initialized `NSInvocationOperation` object or `nil` if the object could not be initialized.

## Discussion

This method is the designated initializer. The receiver tells the invocation object to retain its arguments.

## See Also

### Initialization

- [`initWithTarget:selector:object:`](initwithtarget_selector_object_~ac7680.md) — Returns an `NSInvocationOperation` object initialized with the specified target and selector.
