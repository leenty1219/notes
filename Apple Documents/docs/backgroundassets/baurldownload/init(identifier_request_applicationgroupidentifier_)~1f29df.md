---
title: "init(identifier:request:applicationGroupIdentifier:)"
path: /documentation/backgroundassets/baurldownload/init(identifier:request:applicationgroupidentifier:)
url: https://developer.apple.com/documentation/backgroundassets/baurldownload/init(identifier:request:applicationgroupidentifier:)
kind: init
module: Background Assets
platforms: "iOS 16.1+ (deprecated 16.4), iPadOS 16.1+ (deprecated 16.4), Mac Catalyst 16.1+ (deprecated 16.4), macOS 13.0+ (deprecated 13.3)"
---

# init(identifier:request:applicationGroupIdentifier:)

*Initializer*

Creates a download that uses the specified identifier and App Group.

**Availability:** iOS 16.1+ (deprecated 16.4), iPadOS 16.1+ (deprecated 16.4), Mac Catalyst 16.1+ (deprecated 16.4), macOS 13.0+ (deprecated 13.3)

```swift
convenience init(identifier: String, request: URLRequest, applicationGroupIdentifier: String)
```

## Parameters

- `identifier`: An app-specific string that uniquely identifies the downloadable asset.
- `request`: A URL request that provides request-specific information, such as URL, request type, and body data.
- `applicationGroupIdentifier`: The identifier of the App Group where the system stores finished downloads. For more information about App Groups, see [Configuring app groups](../../xcode/configuring-app-groups.md).

## Discussion

The system requires that all URL requests use Hypertext Transfer Protocol Secure (HTTPS). The [`priority`](../badownload/priority-swift.property.md) of the created download is [`default`](../badownload/priority-swift.struct/default.md).

## See Also

### Creating a download

- [`init(identifier:request:essential:fileSize:applicationGroupIdentifier:priority:)`](init(identifier_request_essential_filesize_applicationgroupidentifier_priority_)~ee4577.md)
- [`init(identifier:request:fileSize:applicationGroupIdentifier:)`](init(identifier_request_filesize_applicationgroupidentifier_)~190f8a.md)
- [`init(identifier:request:applicationGroupIdentifier:priority:)`](init(identifier_request_applicationgroupidentifier_priority_)~bdd1c4.md) — Creates a prioritized download that uses the specified identifier and App Group. *(deprecated)*
