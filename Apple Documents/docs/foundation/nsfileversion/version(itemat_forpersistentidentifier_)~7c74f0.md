---
title: "version(itemAt:forPersistentIdentifier:)"
path: /documentation/foundation/nsfileversion/version(itemat:forpersistentidentifier:)
url: https://developer.apple.com/documentation/foundation/nsfileversion/version(itemat:forpersistentidentifier:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# version(itemAt:forPersistentIdentifier:)

*Type Method*

Returns the version of the file that has the specified persistent ID.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func version(itemAt url: URL, forPersistentIdentifier persistentIdentifier: Any) -> NSFileVersion?
```

## Parameters

- `url`: The URL of the file whose version you want.
- `persistentIdentifier`: The persistent ID of the `NSFileVersion` object you want.

## Return Value

The file version object with the specified ID or `nil` if no such version object exists.

## See Also

### Related Documentation

- [`persistentIdentifier`](persistentidentifier.md) — The identifier for this version of the file.

### Getting the Version of a File

- [`currentVersionOfItem(at:)`](currentversionofitem(at_)~a1bc59.md) — Returns the most recent version object for the file at the specified URL.
- [`otherVersionsOfItem(at:)`](otherversionsofitem(at_)~394e11.md) — Returns all versions of the specified file except the current version.
- [`temporaryDirectoryURLForNewVersionOfItem(at:)`](temporarydirectoryurlfornewversionofitem(at_)~5873a1.md) — Creates and returns a temporary directory to use for saving the contents of the file.
