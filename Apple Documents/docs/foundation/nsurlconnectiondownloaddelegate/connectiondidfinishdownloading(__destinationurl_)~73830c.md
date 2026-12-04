---
title: "connectionDidFinishDownloading(_:destinationURL:)"
path: /documentation/foundation/nsurlconnectiondownloaddelegate/connectiondidfinishdownloading(_:destinationurl:)
url: https://developer.apple.com/documentation/foundation/nsurlconnectiondownloaddelegate/connectiondidfinishdownloading(_:destinationurl:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# connectionDidFinishDownloading(_:destinationURL:)

*Instance Method*

Sent to the delegate when the URL connection has successfully downloaded the URL asset to a destination file.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func connectionDidFinishDownloading(_ connection: NSURLConnection, destinationURL: URL)
```

## Parameters

- `connection`: The URL connection object that downloaded the asset.
- `destinationURL`: A file URL specifying a destination in the file system. For iOS applications, this is a location in the application sandbox.

## Discussion

This method will be called once after a successful download. The file downloaded to `destinationURL` is guaranteed to exist there only for the duration of this method implementation; the delegate should copy or move the file to a more persistent and appropriate location.

## See Also

### Managing Downloads of URL Assets

- [`connection(_:didWriteData:totalBytesWritten:expectedTotalBytes:)`](connection(__didwritedata_totalbyteswritten_expectedtotalbytes_)~142bc8.md) — Sent to the delegate to deliver progress information for a download of a URL asset to a destination file.
- [`connectionDidResumeDownloading(_:totalBytesWritten:expectedTotalBytes:)`](connectiondidresumedownloading(__totalbyteswritten_expectedtotalbytes_)~1a9045.md) — Sent to the delegate when an URL connection resumes downloading a URL asset that was earlier suspended.
