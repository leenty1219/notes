---
title: "kCFXMLTreeErrorLineNumber"
path: /documentation/corefoundation/kcfxmltreeerrorlinenumber
url: https://developer.apple.com/documentation/corefoundation/kcfxmltreeerrorlinenumber
kind: var
module: Core Foundation
platforms: "macOS"
---

# kCFXMLTreeErrorLineNumber

*Global Variable*

Dictionary key whose value is a CFNumber containing the line number where the error was detected. This may not be the line number where the actual XML error is located.

**Availability:** macOS

```swift
let kCFXMLTreeErrorLineNumber: CFString!
```

## See Also

### Constants

- [`kCFXMLTreeErrorDescription`](kcfxmltreeerrordescription.md) — Dictionary key whose value is a CFString containing a readable description of the error.
- [`kCFXMLTreeErrorLocation`](kcfxmltreeerrorlocation.md) — Dictionary key whose value is a CFNumber containing the byte location where the error was detected.
- [`kCFXMLTreeErrorStatusCode`](kcfxmltreeerrorstatuscode.md) — Dictionary key whose value is a CFNumber containing the error status code. See [`CFXMLParser`](cfxmlparser.md) for possible status code values.
