---
title: "kCFXMLTreeErrorStatusCode"
path: /documentation/corefoundation/kcfxmltreeerrorstatuscode
url: https://developer.apple.com/documentation/corefoundation/kcfxmltreeerrorstatuscode
kind: var
module: Core Foundation
platforms: "macOS"
---

# kCFXMLTreeErrorStatusCode

*Global Variable*

Dictionary key whose value is a CFNumber containing the error status code. See [`CFXMLParser`](cfxmlparser.md) for possible status code values.

**Availability:** macOS

```swift
let kCFXMLTreeErrorStatusCode: CFString!
```

## See Also

### Constants

- [`kCFXMLTreeErrorDescription`](kcfxmltreeerrordescription.md) — Dictionary key whose value is a CFString containing a readable description of the error.
- [`kCFXMLTreeErrorLineNumber`](kcfxmltreeerrorlinenumber.md) — Dictionary key whose value is a CFNumber containing the line number where the error was detected. This may not be the line number where the actual XML error is located.
- [`kCFXMLTreeErrorLocation`](kcfxmltreeerrorlocation.md) — Dictionary key whose value is a CFNumber containing the byte location where the error was detected.
