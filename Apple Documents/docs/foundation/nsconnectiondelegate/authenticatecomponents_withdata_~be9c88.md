---
title: "authenticateComponents:withData:"
path: /documentation/foundation/nsconnectiondelegate/authenticatecomponents:withdata:
url: https://developer.apple.com/documentation/foundation/nsconnectiondelegate/authenticatecomponents:withdata:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# authenticateComponents:withData:

*Instance Method*

Returns a Boolean value that indicates whether given authentication data is valid for a given set of components.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (BOOL) authenticateComponents:(NSArray *) components withData:(NSData *) signature;
```

## Parameters

- `components`: An array that contains `NSData` and `NSPort` objects belonging to an `NSPortMessage` object. See the [`PortMessage`](../portmessage.md) class specification for more information.
- `signature`: Authentication data created by the delegate of the peer `NSConnection` object with [`authenticationDataForComponents:`](authenticationdataforcomponents_~71474e.md).

## Return Value

[`true`](../../swift/true.md) if the `signature` provided is valid for `components`, otherwise [`false`](../../swift/false.md).

## Discussion

Use this message for validation of incoming messages. An `NSConnection` object raises an `NSFailedAuthenticationException` on receipt of a remote message the delegate doesn’t authenticate.

## See Also

### Related Documentation

- [Distributed Objects Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DistrObjects/DistrObjects.html#//apple_ref/doc/uid/10000102i)

### Authenticating

- [`authenticationDataForComponents:`](authenticationdataforcomponents_~71474e.md) — Returns an `NSData` object to be used as an authentication stamp for an outgoing message. *(deprecated)*
