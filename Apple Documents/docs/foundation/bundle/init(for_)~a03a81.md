---
title: "init(for:)"
path: /documentation/foundation/bundle/init(for:)
url: https://developer.apple.com/documentation/foundation/bundle/init(for:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(for:)

*Initializer*

Returns the `NSBundle` object with which the specified class is associated.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(for aClass: AnyClass)
```

## Parameters

- `aClass`: A class.

## Return Value

The `NSBundle` object that dynamically loaded `aClass` (a loadable bundle), the `NSBundle` object for the framework in which `aClass` is defined, or the main bundle object if `aClass` was not dynamically loaded or is not defined in a framework. This method creates and returns a new `NSBundle` object if there is no existing bundle associated with `aClass`. Otherwise, the existing instance is returned.

## See Also

### Related Documentation

- [`main`](main.md) — Returns the bundle object that contains the current executable.

### Creating and initializing a bundle

- [`init(url:)`](init(url_)-a2t0~7476a9.md) — Returns an `NSBundle` object that corresponds to the specified file URL.
- [`init(identifier:)`](init(identifier_)~f2299b.md) — Returns the `NSBundle` instance that has the specified bundle identifier.
- [`init(path:)`](init(path_)~ff8356.md) — Returns an `NSBundle` object initialized to correspond to the specified directory.
