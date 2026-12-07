---
title: "init(identifier:request:fileSize:applicationGroupIdentifier:)"
path: /documentation/backgroundassets/baurldownload/init(identifier:request:filesize:applicationgroupidentifier:)
url: https://developer.apple.com/documentation/backgroundassets/baurldownload/init(identifier:request:filesize:applicationgroupidentifier:)
kind: init
module: Background Assets
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 18.4+, visionOS 2.4+"
---

# init(identifier:request:fileSize:applicationGroupIdentifier:)

*Initializer*

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 18.4+, visionOS 2.4+

```swift
convenience init(identifier: String, request: URLRequest, fileSize: Int, applicationGroupIdentifier: String)
```

## Parameters

- `identifier`: A unique identifier that is used to track the download across the app and extension.
- `request`: The request used to perform the download. The URL provided inside of the request must be a https scheme.
- `fileSize`: The size of the file to download. This field must be accurate in order to show the user accurate progress during app installation. If the size does not match the file being downloaded, then the download will fail.
- `applicationGroupIdentifier`: The identifier of the application group that should used to store the finished download.

## Discussion

Constructs a download object to represent the download of a asset located inside of the provided @c request.

## See Also

### Creating a download

- [`init(identifier:request:essential:fileSize:applicationGroupIdentifier:priority:)`](init(identifier_request_essential_filesize_applicationgroupidentifier_priority_)~ee4577.md)
- [`init(identifier:request:applicationGroupIdentifier:)`](init(identifier_request_applicationgroupidentifier_)~1f29df.md) — Creates a download that uses the specified identifier and App Group. *(deprecated)*
- [`init(identifier:request:applicationGroupIdentifier:priority:)`](init(identifier_request_applicationgroupidentifier_priority_)~bdd1c4.md) — Creates a prioritized download that uses the specified identifier and App Group. *(deprecated)*
