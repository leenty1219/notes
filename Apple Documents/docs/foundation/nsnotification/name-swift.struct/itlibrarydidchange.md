---
title: "ITLibraryDidChange"
path: /documentation/foundation/nsnotification/name-swift.struct/itlibrarydidchange
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/itlibrarydidchange
kind: property
module: Foundation
platforms: "macOS 13.0+"
---

# ITLibraryDidChange

*Type Property*

A notification the system posts when a library change occurs.

**Availability:** macOS 13.0+

```swift
static let ITLibraryDidChange: NSNotification.Name
```

## Discussion

Call [`reloadData()`](../../../ituneslibrary/itlibrary/reloaddata().md) to retrieve a new view of the library contents.
