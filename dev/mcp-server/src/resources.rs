//! MCP resources served from repository files.

use std::path::Path;

use rmcp::model::{
    ErrorData, ListResourcesResult, ReadResourceResponse, ReadResourceResult, Resource,
    ResourceContents,
};

use crate::sheets::{FORMAT_RESOURCE_URI, read_format_doc};

const FORMAT_RESOURCE_NAME: &str = "mst-format";
const MARKDOWN_MIME_TYPE: &str = "text/markdown";

/// Lists the resources the server serves.
pub(crate) fn list() -> ListResourcesResult {
    let resource = Resource::new(FORMAT_RESOURCE_URI, FORMAT_RESOURCE_NAME)
        .with_title("The .mst music sheet format")
        .with_description(
            "How to read a .mst sheet and the full format reference: grammar, parser rules, MIDI output, formatter and checker rules.",
        )
        .with_mime_type(MARKDOWN_MIME_TYPE);
    ListResourcesResult::with_all_items(vec![resource])
}

/// Reads one resource by URI, refusing every URI but the format explanation.
pub(crate) fn read(repo_root: &Path, uri: &str) -> Result<ReadResourceResponse, ErrorData> {
    if uri != FORMAT_RESOURCE_URI {
        return Err(ErrorData::resource_not_found(
            format!("unknown resource `{uri}`; the resource is {FORMAT_RESOURCE_URI}"),
            None,
        ));
    }
    let text = read_format_doc(repo_root)
        .map_err(|err| ErrorData::internal_error(err.to_string(), None))?;
    let contents =
        ResourceContents::text(text, FORMAT_RESOURCE_URI).with_mime_type(MARKDOWN_MIME_TYPE);
    Ok(ReadResourceResult::new(vec![contents]).into())
}
