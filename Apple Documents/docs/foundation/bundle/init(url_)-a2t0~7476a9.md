---
title: "init(url:)"
path: /documentation/foundation/bundle/init(url:)-a2t0
url: https://developer.apple.com/documentation/foundation/bundle/init(url:)-a2t0
kind: init
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, visionOS 1.0+"
---

# init(url:)

*Initializer*

Returns an `NSBundle` object that corresponds to the specified file URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, visionOS 1.0+

```swift
convenience init?(url: URL)
```

## Parameters

- `url`: The URL to a directory. This must be a URL for a directory; if it contains any symbolic links, they must be resolvable.

## Return Value

The `NSBundle` object that corresponds to `url`, or `nil` if `url` does not identify an accessible bundle directory.

## Discussion

This method allocates and initializes the returned object if there is no existing `NSBundle` associated with `url`, in which case it returns the existing object.

## See Also

### Creating and initializing a bundle

- [`init(for:)`](init(for_)~a03a81.md) — Returns the `NSBundle` object with which the specified class is associated.
- [`init(identifier:)`](init(identifier_)~f2299b.md) — Returns the `NSBundle` instance that has the specified bundle identifier.
- [`init(path:)`](init(path_)~ff8356.md) — Returns an `NSBundle` object initialized to correspond to the specified directory.
