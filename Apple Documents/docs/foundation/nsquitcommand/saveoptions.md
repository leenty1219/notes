---
title: "saveOptions"
path: /documentation/foundation/nsquitcommand/saveoptions
url: https://developer.apple.com/documentation/foundation/nsquitcommand/saveoptions
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# saveOptions

*Instance Property*

Returns a constant indicating how to deal with closing any modified documents.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var saveOptions: NSSaveOptions { get }
```

## Return Value

A constant indicating how to deal with closing any modified documents. The default value returned is `NSSaveOptionsAsk`. See “Constants” in [`NSCloseCommand`](../nsclosecommand.md) for a list of possible return values.

## See Also

### Related Documentation

- [Cocoa Scripting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_intro/SAppsIntro.html#//apple_ref/doc/uid/TP40002164)
