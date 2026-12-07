---
title: "init(identifier:)"
path: /documentation/foundation/bundle/init(identifier:)
url: https://developer.apple.com/documentation/foundation/bundle/init(identifier:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(identifier:)

*Initializer*

Returns the `NSBundle` instance that has the specified bundle identifier.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(identifier: String)
```

## Parameters

- `identifier`: The identifier for an existing `NSBundle` instance.

## Return Value

The `NSBundle` object with the bundle identifier `identifier`, or `nil` if the requested bundle is not found on the system. This method creates and returns a new `NSBundle` object if there is no existing bundle associated with `identifier`. Otherwise, the existing instance is returned.

## Discussion

This method is typically used by frameworks and plug-ins to locate their own bundle at runtime. This method may be somewhat more efficient than trying to locate the bundle using the [`init(for:)`](init(for_)~a03a81.md) method. However, if the initial lookup of an already loaded and cached bundle with the specified identifier fails, this method uses potentially time-consuming heuristics to attempt to locate the bundle. As an optimization, you can use the [`bundleWithPath:`](../nsbundle/bundlewithpath_~b96437.md) or [`init(url:)`](init(url_)-a2t0~7476a9.md) method instead to avoid file system traversal.

## See Also

### Creating and initializing a bundle

- [`init(url:)`](init(url_)-a2t0~7476a9.md) — Returns an `NSBundle` object that corresponds to the specified file URL.
- [`init(for:)`](init(for_)~a03a81.md) — Returns the `NSBundle` object with which the specified class is associated.
- [`init(path:)`](init(path_)~ff8356.md) — Returns an `NSBundle` object initialized to correspond to the specified directory.
