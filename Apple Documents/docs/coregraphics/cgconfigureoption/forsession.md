---
title: "forSession"
path: /documentation/coregraphics/cgconfigureoption/forsession
url: https://developer.apple.com/documentation/coregraphics/cgconfigureoption/forsession
kind: property
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# forSession

*Type Property*

Changes persist for the lifetime of the current login session. After the current session terminates, the displays revert to the last saved permanent configuration.

**Availability:** Mac Catalyst, macOS

```swift
static var forSession: CGConfigureOption { get }
```

## See Also

### Type Properties

- [`forAppOnly`](forapponly.md) — Changes persist for the lifetime of the current application. After the application terminates, the display configuration settings revert to the current login session.
- [`permanently`](permanently.md)
