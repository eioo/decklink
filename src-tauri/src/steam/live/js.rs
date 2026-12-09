//! Shared JavaScript helpers for Steam's bundled UI runtime.
//!
//! Steam does not expose every service on `SteamClient`. Compatibility tools,
//! for example, live on an internal `CompatManager` service behind the UI
//! bundle's own transport. These helpers locate that transport at run time and
//! decode only the fields DeckLink reads. App IDs are always inserted by Rust
//! as numeric literals, never as user-provided source.

/// Locates Steam's webpack runtime and reads compatibility tools through the
/// internal `CompatManager` service.
///
/// This is fixed source. Callers wrap it in an IIFE together with an operation
/// body so the temporary `const` declarations stay out of Steam's global scope.
pub const COMPAT_TOOLS_HELPER: &str = r#"
const __decklinkWebpackRequire = () => new Promise((resolve, reject) => {
  if (!Array.isArray(window.webpackChunksteamui)) {
    reject(new Error("Steam's webpack runtime is unavailable"));
    return;
  }
  try {
    window.webpackChunksteamui.push([
      [`decklink-${Date.now()}-${Math.random()}`],
      {},
      (require) => resolve(require)
    ]);
  } catch (error) {
    reject(error);
  }
});

const __decklinkModulesMatching = (require, predicate) => {
  const modules = require.m || {};
  return Object.keys(modules).filter((id) => {
    try {
      return predicate(modules[id].toString());
    } catch (_) {
      return false;
    }
  });
};

const __decklinkFindCompatTransport = (require) => {
  const sources = __decklinkModulesMatching(require, (source) =>
    source.length < 4000
    && source.includes("SetDefaultTransport")
    && source.includes("GetDefaultHandlerRegistry")
    && source.includes("GetDefaultTransport")
  );

  for (const id of sources) {
    let exports;
    try { exports = require(id); } catch (_) { continue; }
    for (const key of Object.keys(exports || {})) {
      const accessor = exports[key];
      if (typeof accessor !== "function") continue;
      try {
        const service = accessor();
        if (service && typeof service.GetDefaultTransport === "function") {
          const transport = service.GetDefaultTransport();
          if (transport && typeof transport.SendMsg === "function") return transport;
        }
      } catch (_) {
        // Not the service accessor; keep looking.
      }
    }
  }
  return null;
};

const __decklinkFindCompatMessage = (require) => {
  const sources = __decklinkModulesMatching(require, (source) =>
    source.includes("InitFromPacket")
    && source.includes("InitFromMsg")
    && source.includes("SerializeBody")
    && source.includes("m_cubHeader")
  );

  for (const id of sources) {
    let exports;
    try { exports = require(id); } catch (_) { continue; }
    for (const key of Object.keys(exports || {})) {
      const value = exports[key];
      if (
        value
        && typeof value.Init === "function"
        && typeof value.InitFromMsg === "function"
        && typeof value.InitFromPacket === "function"
      ) {
        return value;
      }
    }
  }
  return null;
};

const __decklinkCompatService = async () => {
  const require = await __decklinkWebpackRequire();
  const transport = __decklinkFindCompatTransport(require);
  const message = __decklinkFindCompatMessage(require);
  return transport && message ? { transport, message } : null;
};

const __decklinkCompatVarint = (value) => {
  const bytes = [];
  let remaining = value >>> 0;
  while (remaining > 127) {
    bytes.push((remaining & 127) | 128);
    remaining = Math.floor(remaining / 128);
  }
  bytes.push(remaining);
  return bytes;
};

const __decklinkReadCompatManager = async (appId) => {
  const service = await __decklinkCompatService();
  if (!service) throw new Error("Steam's CompatManager service was not found");

  class Request {
    constructor() { this.appId = appId >>> 0; }
    serializeBinary() {
      if (!this.appId) return new Uint8Array(0);
      const encoded = __decklinkCompatVarint(this.appId);
      const buffer = new Uint8Array(encoded.length + 1);
      buffer[0] = 8; // field 1, varint: appid
      buffer.set(encoded, 1);
      return buffer;
    }
  }

  class Response {
    constructor() {
      this.tools = [];
      this.aliases = [];
      this.selectedToolIdentifier = "";
      this.defaultToolIdentifier = "";
    }

    static deserializeBinaryFromReader(response, reader) {
      while (reader.nextField() && !reader.isEndGroup()) {
        const field = reader.getFieldNumber();
        if (field === 1 || field === 2) {
          const item = {
            strToolName: "",
            strDisplayName: "",
            bActive: false,
            incompatible: false
          };
          reader.readMessage(item, (target, nested) => {
            while (nested.nextField() && !nested.isEndGroup()) {
              const number = nested.getFieldNumber();
              if (number === 1) target.strToolName = nested.readString();
              else if (number === 2) target.strDisplayName = nested.readString();
              else if (number === 4 && field === 1) target.bActive = nested.readBool();
              else if (number === 6 && field === 1) target.incompatible = nested.readBool();
              else nested.skipField();
            }
          });
          if (field === 1) response.tools.push(item);
          else response.aliases.push(item);
        } else if (field === 3) {
          response.selectedToolIdentifier = reader.readString();
        } else if (field === 4) {
          response.defaultToolIdentifier = reader.readString();
        } else {
          reader.skipField();
        }
      }
    }
  }

  const response = await service.transport.SendMsg(
    "CompatManager.GetCompatTools#1",
    service.message.Init(Request),
    Response,
    { ePrivilege: 1, eClientExecutionSite: 2 }
  );

  if (!response.BIsValid() || !response.BSuccess()) {
    throw new Error(
      response.GetErrorMessage
        ? response.GetErrorMessage()
        : "Steam rejected the compatibility tool request"
    );
  }

  const body = response.Body();
  return {
    tools: [...body.tools, ...body.aliases]
      .filter((tool) => tool.strToolName && !tool.incompatible)
      .map((tool) => ({
        strToolName: tool.strToolName,
        strDisplayName: tool.strDisplayName || tool.strToolName,
        bActive: !!tool.bActive
      })),
    selectedToolIdentifier: body.selectedToolIdentifier || "",
    defaultToolIdentifier: body.defaultToolIdentifier || ""
  };
};

const __decklinkReadCompatTools = async (appId) =>
  (await __decklinkReadCompatManager(appId)).tools;
"#;

/// Wraps an operation body with the compatibility helpers inside a private
/// function scope.
pub fn with_compat_helpers(body: &str) -> String {
    format!("(() => {{\n{COMPAT_TOOLS_HELPER}\n{body}\n}})()")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_helpers_in_a_private_scope() {
        let script = with_compat_helpers("return 1;");

        assert!(script.starts_with("(() => {"));
        assert!(script.ends_with("})()"));
        assert!(script.contains("return 1;"));
        assert!(script.contains("CompatManager.GetCompatTools#1"));
    }
}
