---
title: "kCFXMLTreeErrorDescription"
path: /documentation/corefoundation/kcfxmltreeerrordescription
url: https://developer.apple.com/documentation/corefoundation/kcfxmltreeerrordescription
kind: var
module: Core Foundation
platforms: "macOS"
---

# kCFXMLTreeErrorDescription

*Global Variable*

Dictionary key whose value is a CFString containing a readable description of the error.

**Availability:** macOS

```swift
let kCFXMLTreeErrorDescription: CFString!
```

## See Also

### Constants

- [`kCFXMLTreeErrorLineNumber`](kcfxmltreeerrorlinenumber.md) — Dictionary key whose value is a CFNumber containing the line number where the error was detected. This may not be the line number where the actual XML error is located.
- [`kCFXMLTreeErrorLocation`](kcfxmltreeerrorlocation.md) — Dictionary key whose value is a CFNumber containing the byte location where the error was detected.
- [`kCFXMLTreeErrorStatusCode`](kcfxmltreeerrorstatuscode.md) — Dictionary key whose value is a CFNumber containing the error status code. See [`CFXMLParser`](cfxmlparser.md) for possible status code values.
