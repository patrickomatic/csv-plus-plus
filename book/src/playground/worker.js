import { compile_preview, compile_xlsx } from "./csvpp.js";

self.onmessage = async ({ data: { id, source, options, excel } }) => {
    try {
        if (excel) {
            const bytes = await compile_xlsx(source, options);
            self.postMessage({ id, bytes }, [bytes.buffer]);
        } else {
            self.postMessage({ id, result: await compile_preview(source, options) });
        }
    } catch (error) {
        self.postMessage({ id, error: String(error), trapped: error instanceof WebAssembly.RuntimeError });
    }
};
