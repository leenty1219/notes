---
title: "suite(forAppleEventCode:)"
path: /documentation/foundation/nsscriptsuiteregistry/suite(forappleeventcode:)
url: https://developer.apple.com/documentation/foundation/nsscriptsuiteregistry/suite(forappleeventcode:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# suite(forAppleEventCode:)

*Instance Method*

Returns the name of the suite definition associated with the given four-character Apple event code, `code`.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func suite(forAppleEventCode appleEventCode: FourCharCode) -> String?
```

## See Also

### Getting Suite Information

- [`suiteNames`](suitenames.md) — Returns the names of the suite definitions currently loaded by the application.
