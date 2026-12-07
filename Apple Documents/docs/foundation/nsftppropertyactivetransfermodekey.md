---
title: "NSFTPPropertyActiveTransferModeKey"
path: /documentation/foundation/nsftppropertyactivetransfermodekey
url: https://developer.apple.com/documentation/foundation/nsftppropertyactivetransfermodekey
kind: var
module: Foundation
platforms: "macOS 10.2+ (deprecated 10.4)"
---

# NSFTPPropertyActiveTransferModeKey

*Global Variable*

Key for retrieving whether in active transfer mode, returned as a boolean wrapped in an `NSNumber` object.

**Availability:** macOS 10.2+ (deprecated 10.4)

```occ
extern NSString * const NSFTPPropertyActiveTransferModeKey;
```

## Discussion

The default value for this key is [`false`](../swift/false.md) (passive mode).

## See Also

### Resource Property Keys

- [`NSFTPPropertyFTPProxy`](nsftppropertyftpproxy.md) — `NSDictionary` containing proxy information to use in place of proxy identified in `SystemConfiguration.framework`. *(deprecated)*
- [`NSFTPPropertyFileOffsetKey`](nsftppropertyfileoffsetkey.md) — Key for retrieving the file offset, returned as an `NSNumber` object. The default value for this key is zero. *(deprecated)*
- [`NSFTPPropertyUserLoginKey`](nsftppropertyuserloginkey.md) — Key for the user login, returned as an `NSString` object. *(deprecated)*
- [`NSFTPPropertyUserPasswordKey`](nsftppropertyuserpasswordkey.md) — Key for the user password, returned as an `NSString` object. *(deprecated)*
- [`NSHTTPPropertyErrorPageDataKey`](nshttppropertyerrorpagedatakey.md) — Key for retrieving an error page as an `NSData` object. *(deprecated)*
- [`NSHTTPPropertyHTTPProxy`](nshttppropertyhttpproxy.md) — Key for retrieving the `NSDictionary` object containing proxy information to use in place of proxy identified in `SystemConfiguration.framework`. *(deprecated)*
- [`NSHTTPPropertyRedirectionHeadersKey`](nshttppropertyredirectionheaderskey.md) — Key for retrieving the redirection headers as an `NSDictionary` object with each header value keyed to the header name. *(deprecated)*
- [`NSHTTPPropertyServerHTTPVersionKey`](nshttppropertyserverhttpversionkey.md) — Key for retrieving the HTTP version as an `NSString` object containing the initial server status line up to the first space. *(deprecated)*
- [`NSHTTPPropertyStatusCodeKey`](nshttppropertystatuscodekey.md) — Key for the status code, returned as an integer wrapped in an `NSNumber` object. *(deprecated)*
- [`NSHTTPPropertyStatusReasonKey`](nshttppropertystatusreasonkey.md) — Key for the remainder of the HTTP status line following the status code, returned as an `NSString` object. *(deprecated)*
