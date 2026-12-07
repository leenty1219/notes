---
title: "url(forAuxiliaryExecutable:)"
path: /documentation/foundation/bundle/url(forauxiliaryexecutable:)
url: https://developer.apple.com/documentation/foundation/bundle/url(forauxiliaryexecutable:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# url(forAuxiliaryExecutable:)

*Instance Method*

Returns the file URL of the executable with the specified name in the receiver’s bundle.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func url(forAuxiliaryExecutable executableName: String) -> URL?
```

## Parameters

- `executableName`: The name of an executable file.

## Return Value

The file URL of the executable `executableName` in the receiver’s bundle.

## Discussion

This method returns the appropriate path for modern application and framework bundles. This method may not return a URL for non-standard bundle formats or for some older bundle formats.

## See Also

### Getting the standard bundle directories

- [`resourceURL`](resourceurl.md) — The file URL of the bundle’s subdirectory containing resource files.
- [`executableURL`](executableurl.md) — The file URL of the receiver’s executable file.
- [`privateFrameworksURL`](privateframeworksurl.md) — The file URL of the bundle’s subdirectory containing private frameworks.
- [`sharedFrameworksURL`](sharedframeworksurl.md) — The file URL of the receiver’s subdirectory containing shared frameworks.
- [`builtInPlugInsURL`](builtinpluginsurl.md) — The file URL of the receiver’s subdirectory containing plug-ins.
- [`sharedSupportURL`](sharedsupporturl.md) — The file URL of the bundle’s subdirectory containing shared support files.
- [`appStoreReceiptURL`](appstorereceipturl.md) — The file URL for the bundle’s App Store receipt. *(deprecated)*
- [`resourcePath`](resourcepath.md) — The full pathname of the bundle’s subdirectory containing resources.
- [`executablePath`](executablepath.md) — The full pathname of the receiver’s executable file.
- [`privateFrameworksPath`](privateframeworkspath.md) — The full pathname of the bundle’s subdirectory containing private frameworks.
- [`sharedFrameworksPath`](sharedframeworkspath.md) — The full pathname of the bundle’s subdirectory containing shared frameworks.
- [`builtInPlugInsPath`](builtinpluginspath.md) — The full pathname of the receiver’s subdirectory containing plug-ins.
- [`path(forAuxiliaryExecutable:)`](path(forauxiliaryexecutable_)~796403.md) — Returns the full pathname of the executable with the specified name in the receiver’s bundle.
- [`sharedSupportPath`](sharedsupportpath.md) — The full pathname of the bundle’s subdirectory containing shared support files.
