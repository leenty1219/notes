---
title: "NSClassDescriptionNeededForClass"
path: /documentation/foundation/nsnotification/name-swift.struct/nsclassdescriptionneededforclass
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/nsclassdescriptionneededforclass
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSClassDescriptionNeededForClass

*Type Property*

Posted by [`init(for:)`](../../nsclassdescription/init(for_)~a03a81.md) when a class description cannot be found for a class.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
static let NSClassDescriptionNeededForClass: NSNotification.Name
```

## Discussion

After the notification is processed, [`init(for:)`](../../nsclassdescription/init(for_)~a03a81.md) checks for a class description again. This checking allows an observer to register class descriptions lazily. The notification is posted only once for any given class, even if the class description remains undefined.

The notification object is the class object for which the class description is requested. This notification does not contain a `userInfo` dictionary.
