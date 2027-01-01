//! Drop local files and demonstrate how a host responds to a retry.
//! The example never transmits data or starts a background job.

use liora_components::{Upload, UploadFile, UploadStatus};

pub fn upload_drag() -> Upload {
    Upload::new()
        .drag(true)
        .multiple(true)
        .accept(".png,.jpg,.jpeg,.pdf")
        .max_size(2 * 1024 * 1024)
        .button_text("将文件拖到这里，或点击选择")
        .tip("只在本地演示，重试会将示例文件的进度设为 45%。")
        .on_retry(|upload, file, _, cx| {
            // Simulate a host progress report without transferring user data.
            upload.set_file_state(&file.id, UploadStatus::Uploading, 45, None, cx);
        })
        .width_lg()
        .add_file(
            UploadFile::new("error", "合同扫描件.jpg")
                .size(820_000)
                .status(UploadStatus::Error)
                .description("网络中断"),
        )
}
