---
title: "forAppOnly"
path: /documentation/coregraphics/cgconfigureoption/forapponly
url: https://developer.apple.com/documentation/coregraphics/cgconfigureoption/forapponly
kind: property
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# forAppOnly

*Type Property*

Changes persist for the lifetime of the current application. After the application terminates, the display configuration settings revert to the current login session.

**Availability:** Mac Catalyst, macOS

```swift
static var forAppOnly: CGConfigureOption { get }
```

## See Also

### Type Properties

- [`forSession`](forsession.md) — Changes persist for the lifetime of the current login session. After the current session terminates, the displays revert to the last saved permanent configuration.
- [`permanently`](permanently.md)
