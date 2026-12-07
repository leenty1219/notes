---
title: "CMSDecoderUpdateMessage(_:_:_:)"
path: /documentation/security/cmsdecoderupdatemessage(_:_:_:)
url: https://developer.apple.com/documentation/security/cmsdecoderupdatemessage(_:_:_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSDecoderUpdateMessage(_:_:_:)

*Function*

Feeds raw bytes of the message to be decoded into the decoder.

**Availability:** macOS 10.5+

```swift
func CMSDecoderUpdateMessage(_ cmsDecoder: CMSDecoder, _ msgBytes: UnsafeRawPointer, _ msgBytesLen: Int) -> OSStatus
```

## Parameters

- `cmsDecoder`: The CMSDecoder reference returned by the `CMSDecoderCreate` function.
- `msgBytes`: A pointer to the data to be decoded.
- `msgBytesLen`: The length of the data, in bytes.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md). Returns [`errSecUnknownFormat`](errsecunknownformat.md) upon detection of an improperly formatted CMS message.

## Discussion

This function can be called multiple times. Call the `CMSDecoderFinalizeMessage` function when you have no more data to decode.

## See Also

### Related Documentation

- [`CMSDecoderCreate(_:)`](cmsdecodercreate(__)~9737a0.md) — Creates a CMSDecoder reference.
