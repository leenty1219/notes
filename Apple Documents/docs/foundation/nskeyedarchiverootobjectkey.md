---
title: "NSKeyedArchiveRootObjectKey"
path: /documentation/foundation/nskeyedarchiverootobjectkey
url: https://developer.apple.com/documentation/foundation/nskeyedarchiverootobjectkey
kind: var
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSKeyedArchiveRootObjectKey

*Global Variable*

Archives created using the class method [`archivedData(withRootObject:)`](nskeyedarchiver/archiveddata(withrootobject_)~fb3537.md) use this key for the root object in the hierarchy of encoded objects. The [`NSKeyedUnarchiver`](nskeyedunarchiver.md) class method [`unarchiveObject(with:)`](nskeyedunarchiver/unarchiveobject(with_)~18cc91.md) looks for this root key as well.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let NSKeyedArchiveRootObjectKey: String
```
