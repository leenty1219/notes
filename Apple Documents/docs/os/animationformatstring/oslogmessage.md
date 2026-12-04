---
title: "AnimationFormatString.OSLogMessage"
path: /documentation/os/animationformatstring/oslogmessage
url: https://developer.apple.com/documentation/os/animationformatstring/oslogmessage
kind: struct
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# AnimationFormatString.OSLogMessage

*Structure*

A log message that includes an animation tag.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
@frozen struct OSLogMessage
```

## Overview

An [`AnimationFormatString.OSLogMessage`](oslogmessage.md) structure contains a message that you construct from a string interpolation or string literal. This message includes an additional animation tag. Don’t create this structure directly. The system creates one automatically when you log a message using the [`os_signpost(_:dso:log:name:signpostID:_:_:)`](../os_signpost(__dso_log_name_signpostid_____)-nez5~e423d4.md) function

## Topics

### Creating a Format String

- [`init(stringLiteral:)`](oslogmessage/init(stringliteral_)~548cd7.md) — Creates a log message using a string literal.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`ExpressibleByExtendedGraphemeClusterLiteral`](../../swift/expressiblebyextendedgraphemeclusterliteral.md) — A type that can be initialized with a string literal containing a single extended grapheme cluster.
- [`ExpressibleByStringLiteral`](../../swift/expressiblebystringliteral.md) — A type that can be initialized with a string literal.
- [`ExpressibleByUnicodeScalarLiteral`](../../swift/expressiblebyunicodescalarliteral.md) — A type that can be initialized with a string literal containing a single Unicode scalar value.
