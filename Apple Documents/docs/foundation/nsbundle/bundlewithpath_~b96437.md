---
title: "bundleWithPath:"
path: /documentation/foundation/nsbundle/bundlewithpath:
url: https://developer.apple.com/documentation/foundation/nsbundle/bundlewithpath:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# bundleWithPath:

*Type Method*

Returns an `NSBundle` object that corresponds to the specified directory.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) bundleWithPath:(NSString *) path;
```

## Parameters

- `path`: The path to a directory. This must be a full pathname for a directory; if it contains any symbolic links, they must be resolvable.

## Return Value

The `NSBundle` object that corresponds to `path`, or `nil` if `path` does not identify an accessible bundle directory.

## Discussion

This method allocates and initializes the returned object if there is no existing `NSBundle` associated with `path`, in which case it returns the existing object.

## See Also

### Related Documentation

- [`main`](../bundle/main.md) — Returns the bundle object that contains the current executable.

### Creating and initializing a bundle

- [`init(url:)`](../bundle/init(url_)-a2t0~7476a9.md) — Returns an `NSBundle` object that corresponds to the specified file URL.
- [`init(for:)`](../bundle/init(for_)~a03a81.md) — Returns the `NSBundle` object with which the specified class is associated.
- [`init(identifier:)`](../bundle/init(identifier_)~f2299b.md) — Returns the `NSBundle` instance that has the specified bundle identifier.
- [`init(path:)`](../bundle/init(path_)~ff8356.md) — Returns an `NSBundle` object initialized to correspond to the specified directory.
