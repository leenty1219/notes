---
title: "currentVersionOfItem(at:)"
path: /documentation/foundation/nsfileversion/currentversionofitem(at:)
url: https://developer.apple.com/documentation/foundation/nsfileversion/currentversionofitem(at:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# currentVersionOfItem(at:)

*Type Method*

Returns the most recent version object for the file at the specified URL.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func currentVersionOfItem(at url: URL) -> NSFileVersion?
```

## Parameters

- `url`: The URL of the file whose version object you want.

## Return Value

The version object representing the current version of the file or `nil` if there is no such file.

## See Also

### Getting the Version of a File

- [`otherVersionsOfItem(at:)`](otherversionsofitem(at_)~394e11.md) — Returns all versions of the specified file except the current version.
- [`version(itemAt:forPersistentIdentifier:)`](version(itemat_forpersistentidentifier_)~7c74f0.md) — Returns the version of the file that has the specified persistent ID.
- [`temporaryDirectoryURLForNewVersionOfItem(at:)`](temporarydirectoryurlfornewversionofitem(at_)~5873a1.md) — Creates and returns a temporary directory to use for saving the contents of the file.
