---
title: "FileManager.URLRelationship.contains"
path: /documentation/foundation/filemanager/urlrelationship/contains
url: https://developer.apple.com/documentation/foundation/filemanager/urlrelationship/contains
kind: case
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# FileManager.URLRelationship.contains

*Case*

The directory contains the specified item.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case contains
```

## See Also

### URL Relationships

- [`FileManager.URLRelationship.same`](same.md) — The directory and the item are the same. This relationship occurs when the value of the [`fileResourceIdentifierKey`](../../urlresourcekey/fileresourceidentifierkey.md) is the same for the directory and item.
- [`FileManager.URLRelationship.other`](other.md) — The directory does not contain the item and is not the same as the item.
