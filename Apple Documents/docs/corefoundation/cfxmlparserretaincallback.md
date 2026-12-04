---
title: "CFXMLParserRetainCallBack"
path: /documentation/corefoundation/cfxmlparserretaincallback
url: https://developer.apple.com/documentation/corefoundation/cfxmlparserretaincallback
kind: typealias
module: Core Foundation
platforms: "macOS"
---

# CFXMLParserRetainCallBack

*Type Alias*

Callback function invoked by the parser when it needs another reference to the information pointer.

**Availability:** macOS

```swift
typealias CFXMLParserRetainCallBack = (UnsafeRawPointer?) -> UnsafeRawPointer?
```

## Parameters

- `info`: The program-defined context data you specified in the [`CFXMLParserContext`](cfxmlparsercontext.md) structure when creating the parser.

## See Also

### Callbacks

- [`CFXMLParserAddChildCallBack`](cfxmlparseraddchildcallback.md) — Callback function invoked by the parser to notify your application of parent/child relationships between XML structures.
- [`CFXMLParserCopyDescriptionCallBack`](cfxmlparsercopydescriptioncallback.md) — Callback function invoked by the parser when handling the information pointer.
- [`CFXMLParserCreateXMLStructureCallBack`](cfxmlparsercreatexmlstructurecallback.md) — Callback function invoked when the parser encounters an XML open tag.
- [`CFXMLParserEndXMLStructureCallBack`](cfxmlparserendxmlstructurecallback.md) — Callback function invoked by the parser to notify your application that an XML structure (and all its children) have been completely parsed.
- [`CFXMLParserHandleErrorCallBack`](cfxmlparserhandleerrorcallback.md) — Callback function invoked by the parser to notify your application that an error has occurred.
- [`CFXMLParserReleaseCallBack`](cfxmlparserreleasecallback.md) — Callback function invoked by the parser when it wants to release a reference to the information pointer.
- [`CFXMLParserResolveExternalEntityCallBack`](cfxmlparserresolveexternalentitycallback.md) — Callback function invoked by the parser to notify your application that an external entity has been referenced.
