---
title: "NFCTagReaderSession.PollingOption"
path: /documentation/corenfc/nfctagreadersession/pollingoption
url: https://developer.apple.com/documentation/corenfc/nfctagreadersession/pollingoption
kind: struct
module: Core NFC
platforms: "iOS, iPadOS, Mac Catalyst"
---

# NFCTagReaderSession.PollingOption

*Structure*

Options that determine the type of tags that a reader session should detect during a polling sequence.

**Availability:** iOS, iPadOS, Mac Catalyst

```swift
struct PollingOption
```

## Overview

You can combine options to have the reader session scan and detect different tag types at the same time.

## Topics

### Polling Options

- [`iso14443`](pollingoption/iso14443.md) — The option for detecting ISO 7816-compatible and MIFARE tags.
- [`iso15693`](pollingoption/iso15693.md) — The option for detecting ISO 15693 tags.
- [`iso18092`](pollingoption/iso18092.md) — The option for detecting FeliCa tags.

### Initializers

- [`init(rawValue:)`](pollingoption/init(rawvalue_)~856649.md)

### Type Properties

- [`pace`](pollingoption/pace.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Creating a Tag Reader Session

- [`init(pollingOption:delegate:queue:)`](init(pollingoption_delegate_queue_)~afb577.md) — Creates an NFC tag reader session. *(deprecated)*
- [`NFCTagReaderSessionDelegate`](../nfctagreadersessiondelegate-2joku.md) — A protocol that an object implements to receive callbacks sent from an NFC tag reader session.
