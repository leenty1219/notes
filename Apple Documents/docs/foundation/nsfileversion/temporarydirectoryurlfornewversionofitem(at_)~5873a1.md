---
title: "temporaryDirectoryURLForNewVersionOfItem(at:)"
path: /documentation/foundation/nsfileversion/temporarydirectoryurlfornewversionofitem(at:)
url: https://developer.apple.com/documentation/foundation/nsfileversion/temporarydirectoryurlfornewversionofitem(at:)
kind: method
module: Foundation
platforms: "macOS 10.7+"
---

# temporaryDirectoryURLForNewVersionOfItem(at:)

*Type Method*

Creates and returns a temporary directory to use for saving the contents of the file.

**Availability:** macOS 10.7+

```swift
class func temporaryDirectoryURLForNewVersionOfItem(at url: URL) -> URL
```

## Parameters

- `url`: The URL of the file whose contents you want to save.

## Return Value

A URL identifying the temporary directory in which to create a the new file. You must delete the directory specified by this URL after you have created the file and moved it to its proper location.

## Discussion

You can use this method in situations where you want to create a file in a temporary location. For example, you might use this method when saving the contents of a file to disk for the first time. When you finish creating the temporary file, move it to a more appropriate location, such as the user’s `Documents` directory. You must delete the directory returned by this method when you are done with it.

## See Also

### Getting the Version of a File

- [`currentVersionOfItem(at:)`](currentversionofitem(at_)~a1bc59.md) — Returns the most recent version object for the file at the specified URL.
- [`otherVersionsOfItem(at:)`](otherversionsofitem(at_)~394e11.md) — Returns all versions of the specified file except the current version.
- [`version(itemAt:forPersistentIdentifier:)`](version(itemat_forpersistentidentifier_)~7c74f0.md) — Returns the version of the file that has the specified persistent ID.
