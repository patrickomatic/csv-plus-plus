import init, { compile, preview } from "./pkg/csvpp.js";

let ready;

async function render(source, { files = {}, delimiter = "," } = {}, excel) {
    // Concurrent first calls share the download. Allow a retry after a network error.
    ready ??= init().catch(error => {
        ready = undefined;
        throw error;
    });
    await ready;
    return compile(source, JSON.stringify(files), delimiter, excel);
}

export async function compile_csv(source, options) {
    return new TextDecoder().decode(await render(source, options, false));
}

export async function compile_xlsx(source, options) {
    return render(source, options, true);
}

export async function compile_preview(source, options) {
    const csv = await compile_csv(source, options);
    const [count, width, rows] = JSON.parse(preview(csv));
    return { csv, count, width, rows };
}
