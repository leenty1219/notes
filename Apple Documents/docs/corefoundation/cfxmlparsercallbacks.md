---
title: "CFXMLParserCallBacks"
path: /documentation/corefoundation/cfxmlparsercallbacks
url: https://developer.apple.com/documentation/corefoundation/cfxmlparsercallbacks
kind: struct
module: Core Foundation
platforms: "macOS"
---

# CFXMLParserCallBacks

*Structure*

Contains version information and function pointers to callbacks needed when parsing XML.

**Availability:** macOS

```swift
struct CFXMLParserCallBacks
```

## Overview

This structure is passed to one of the `CFXMLParserCreate...` functions. Only the `createXMLStructure`, `addChild`, and `endXMLStructure` fields are required. Set the others to `NULL` if you don’t wish to implement them.

## Topics

### Initializers

- [`init()`](cfxmlparsercallbacks/init().md)
- [`init(version:createXMLStructure:addChild:endXMLStructure:resolveExternalEntity:handleError:)`](cfxmlparsercallbacks/init(version_createxmlstructure_addchild_endxmlstructure_resolveexternalentity_handleerror_)~75e92a.md)

### Instance Properties

- [`addChild`](cfxmlparsercallbacks/addchild.md) — Called when a child is added.
- [`createXMLStructure`](cfxmlparsercallbacks/createxmlstructure.md) — Called when an XML structure is created.
- [`endXMLStructure`](cfxmlparsercallbacks/endxmlstructure.md) — Called when an XML structure has ended.
- [`handleError`](cfxmlparsercallbacks/handleerror.md) — Called when a parse error needs to be handled.
- [`resolveExternalEntity`](cfxmlparsercallbacks/resolveexternalentity.md) — Called when an external entity needs to be resolved.
- [`version`](cfxmlparsercallbacks/version.md) — Version number. Must be `0`.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Data Types

- [`CFXMLParserContext`](cfxmlparsercontext.md) — Contains version information and function pointers to callbacks used when handling a program-defined context.
