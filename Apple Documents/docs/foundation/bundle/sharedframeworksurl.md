---
title: "sharedFrameworksURL"
path: /documentation/foundation/bundle/sharedframeworksurl
url: https://developer.apple.com/documentation/foundation/bundle/sharedframeworksurl
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sharedFrameworksURL

*Instance Property*

The file URL of the receiver’s subdirectory containing shared frameworks.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var sharedFrameworksURL: URL? { get }
```

## Discussion

This property contains the appropriate path for modern application and framework bundles. This property may not contain a URL for non-standard bundle formats or for some older bundle formats.

## See Also

### Getting the standard bundle directories

- [`resourceURL`](resourceurl.md) — The file URL of the bundle’s subdirectory containing resource files.
- [`executableURL`](executableurl.md) — The file URL of the receiver’s executable file.
- [`privateFrameworksURL`](privateframeworksurl.md) — The file URL of the bundle’s subdirectory containing private frameworks.
- [`builtInPlugInsURL`](builtinpluginsurl.md) — The file URL of the receiver’s subdirectory containing plug-ins.
- [`url(forAuxiliaryExecutable:)`](url(forauxiliaryexecutable_)~da8d73.md) — Returns the file URL of the executable with the specified name in the receiver’s bundle.
- [`sharedSupportURL`](sharedsupporturl.md) — The file URL of the bundle’s subdirectory containing shared support files.
- [`appStoreReceiptURL`](appstorereceipturl.md) — The file URL for the bundle’s App Store receipt. *(deprecated)*
- [`resourcePath`](resourcepath.md) — The full pathname of the bundle’s subdirectory containing resources.
- [`executablePath`](executablepath.md) — The full pathname of the receiver’s executable file.
- [`privateFrameworksPath`](privateframeworkspath.md) — The full pathname of the bundle’s subdirectory containing private frameworks.
- [`sharedFrameworksPath`](sharedframeworkspath.md) — The full pathname of the bundle’s subdirectory containing shared frameworks.
- [`builtInPlugInsPath`](builtinpluginspath.md) — The full pathname of the receiver’s subdirectory containing plug-ins.
- [`path(forAuxiliaryExecutable:)`](path(forauxiliaryexecutable_)~796403.md) — Returns the full pathname of the executable with the specified name in the receiver’s bundle.
- [`sharedSupportPath`](sharedsupportpath.md) — The full pathname of the bundle’s subdirectory containing shared support files.
