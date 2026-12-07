---
title: "NSUInteger"
path: /documentation/objectivec/nsuinteger
url: https://developer.apple.com/documentation/objectivec/nsuinteger
kind: typealias
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# NSUInteger

*Type Alias*

Describes an unsigned integer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
typedef unsigned long NSUInteger;
```

## Discussion

When building 32-bit applications, NSUInteger is a 32-bit unsigned integer. A 64-bit application treats NSUInteger as a 64-bit unsigned integer

## Topics

### Constants

- [`NSUIntegerMax`](nsuintegermax.md) — The maximum value for an `NSUInteger`.

## See Also

### Data Types

- [`NSInteger`](nsinteger.md) — Describes an integer.
- [`objc_exception_handler`](objc_exception_handler.md)
- [`objc_exception_matcher`](objc_exception_matcher.md)
- [`objc_exception_preprocessor`](objc_exception_preprocessor.md)
- [`objc_func_loadImage`](objc_func_loadimage.md)
- [`objc_hook_getClass`](objc_hook_getclass.md)
- [`objc_hook_getImageName`](objc_hook_getimagename.md)
- [`objc_hook_lazyClassNamer`](objc_hook_lazyclassnamer.md)
- [`objc_objectptr_t`](objc_objectptr_t.md)
- [`objc_uncaught_exception_handler`](objc_uncaught_exception_handler.md)
- [`objc_zone_t`](objc_zone_t.md)
