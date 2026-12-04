---
title: "FileManager.URLRelationship.same"
path: /documentation/foundation/filemanager/urlrelationship/same
url: https://developer.apple.com/documentation/foundation/filemanager/urlrelationship/same
kind: case
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# FileManager.URLRelationship.same

*Case*

The directory and the item are the same. This relationship occurs when the value of the [`fileResourceIdentifierKey`](../../urlresourcekey/fileresourceidentifierkey.md) is the same for the directory and item.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case same
```

## See Also

### URL Relationships

- [`FileManager.URLRelationship.contains`](contains.md) — The directory contains the specified item.
- [`FileManager.URLRelationship.other`](other.md) — The directory does not contain the item and is not the same as the item.
