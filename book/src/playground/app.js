const host = document.getElementById("csvpp-playground");
// mdBook leaves an open desktop sidebar covering the page on rotation.
matchMedia("(max-width: 619px)").addEventListener("change", event => {
    if (event.matches && document.querySelector("#sidebar-toggle-anchor:checked")) {
        document.getElementById("sidebar-toggle")?.click();
    }
});
const root = host.attachShadow({ mode: "open" });
const $ = selector => root.querySelector(selector);
const style = document.createElement("link");
style.rel = "stylesheet";
style.href = new URL("./style.css", import.meta.url);

root.innerHTML = [
    '<section aria-label="csv++ playground">',
    '<header><label>Example <select id="example"></select></label>',
    '<label>Delimiter <select id="delimiter"><option value=",">Comma</option><option value="|">Pipe</option><option value=";">Semicolon</option><option value="\\t">Tab</option></select></label>',
    '<button id="reset">Reset</button></header>',
    '<div class="panels"><div class="source">',
    '<div class="files"><nav aria-label="Project files"></nav><button id="add">+ File</button></div>',
    '<div class="editor"><div class="numbers" aria-hidden="true"></div>',
    '<textarea aria-label="Source code" wrap="off" spellcheck="false" autocorrect="off" autocapitalize="off"></textarea></div></div>',
    '<div class="output"><div class="views"><button id="grid" aria-pressed="true">Grid</button><button id="csv" aria-pressed="false">CSV</button><span id="size"></span></div>',
    '<div class="preview" tabindex="0" aria-label="Compiled output"></div></div></div>',
    '<footer><span role="status" id="state">Loading compiler…</span><div class="downloads">',
    '<button id="saveCsv" disabled>Download CSV</button><button id="saveExcel" disabled>Download Excel</button>',
    '</div></footer></section>',
].join("");
root.prepend(style);

const examples = {
    "Coffee cart": {
        "main.csvpp": "price := 5\n---\nDrink,Qty,Total\nCoffee,[[var=qty]]3,=qty * price\nTea,2,=B3 * 4\nCocoa,4,=B4 * 6\nTotal,,=SUM(C2:C4)"
    },
    "Row fills": {
        "main.csvpp": "tax := 0.08\n---\nPrice,Tax,Total\n![[fill=5]][[var=p]]10,=p * tax,=p + p * tax"
    },
    "Excel styles": {
        "main.csvpp": "heading := [[text=bold color=DBF5EA]]\nlow := [[color=#B423181A fontcolor=B42318 text=bold]]\n---\n![[#heading]]Item,Stock\nTea,42\nCoffee,[[#low note='Reorder soon']]3\nCocoa,[[#low]]2"
    },
    "Modules": {
        "main.csvpp": "use rates\n---\nItem,Units,Cost\nCoffee,12,=B2 * rate\nTea,8,=B3 * rate",
        "rates.csvpp": "rate := 5\n---"
    }
};
for (const name of Object.keys(examples)) $("#example").add(new Option(name, name));

const drafts = new Map();
let project, result, timer, timeout, worker;
let revision = 0;
const editor = $("textarea");
const output = $(".preview");

function selectFile(name) {
    project.current = name;
    const nav = $("nav");
    nav.replaceChildren();
    for (const file of Object.keys(project.files)) {
        const button = document.createElement("button");
        button.textContent = file;
        button.setAttribute("aria-pressed", file === name);
        button.onclick = () => selectFile(file);
        nav.append(button);
    }
    editor.value = project.files[name];
    editor.scrollTop = editor.scrollLeft = 0;
    editor.setAttribute("aria-label", "Source code for " + name);
    lineNumbers();
    const tab = nav.querySelector('[aria-pressed="true"]');
    nav.scrollLeft = tab.offsetLeft - nav.offsetLeft;
}

function lineNumbers() {
    const count = editor.value.split("\n").length;
    $(".numbers").textContent = Array.from({length: count}, (_, i) => i + 1).join("\n");
    $(".numbers").scrollTop = editor.scrollTop;
}
editor.onscroll = () => { $(".numbers").scrollTop = editor.scrollTop; };
editor.oninput = () => {
    project.files[project.current] = editor.value;
    lineNumbers();
    schedule();
};
function openExample() {
    const name = $("#example").value;
    if (!drafts.has(name)) {
        drafts.set(name, { files: {...examples[name]}, current: "main.csvpp", delimiter: "," });
    }
    project = drafts.get(name);
    $("#delimiter").value = project.delimiter;
    selectFile(project.current);
    schedule(0);
}
$("#example").onchange = openExample;
$("#delimiter").onchange = event => {
    project.delimiter = event.target.value;
    schedule(0);
};
$("#reset").onclick = () => {
    if (confirm("Restore the original example? This discards edits to this example only.")) {
        drafts.delete($("#example").value);
        openExample();
    }
};
$("#add").onclick = () => {
    const input = prompt("Module name, for example prices");
    if (!input) return;
    const name = input.trim().replace(/\.csvpp$/, "");
    if (!/^[A-Za-z_][A-Za-z0-9_]*$/.test(name)) {
        alert("Start with a letter or underscore and use letters, numbers and underscores.");
        return;
    }
    const file = name + ".csvpp";
    project.files[file] ??= "value := 10\n---";
    selectFile(file);
    editor.focus();
    schedule(0);
};

function render() {
    if (!result) return;
    output.replaceChildren();
    output.scrollTop = output.scrollLeft = 0;
    if ($("#csv").getAttribute("aria-pressed") === "true") {
        const raw = document.createElement("pre");
        raw.textContent = result.csv;
        output.append(raw);
        return;
    }
    if (!result.count) {
        output.textContent = "Enter a row to preview it.";
        return;
    }
    const table = document.createElement("table");
    const header = table.createTHead().insertRow();
    header.append(document.createElement("th"));
    for (let i = 0; i < Math.min(result.width, 30); i++) {
        const th = document.createElement("th");
        th.textContent = (i >= 26 ? "A" : "") + String.fromCharCode(65 + i % 26);
        header.append(th);
    }
    const body = table.createTBody();
    for (const [i, row] of result.rows.entries()) {
        const tr = body.insertRow();
        const th = document.createElement("th");
        th.textContent = i + 1;
        tr.append(th);
        for (const value of row) {
            const cell = tr.insertCell();
            cell.textContent = value;
            if (value.startsWith("=")) cell.className = "formula";
            else if (value && Number.isFinite(Number(value))) cell.className = "number";
        }
    }
    output.append(table);
}
for (const view of ["grid", "csv"]) {
    $("#" + view).onclick = () => {
        $("#grid").setAttribute("aria-pressed", view === "grid");
        $("#csv").setAttribute("aria-pressed", view === "csv");
        render();
    };
}

function status(message, state) {
    $("#state").textContent = message;
    $("#state").className = state;
    $("#saveCsv").disabled = $("#saveExcel").disabled = state !== "ready";
}
function stopWorker() {
    worker?.terminate();
    worker = undefined;
    clearTimeout(timeout);
}
function failure(message) {
    result = undefined;
    output.replaceChildren();
    const error = document.createElement("pre");
    error.className = "error";
    error.textContent = message;
    output.append(error);
    status("Compile error", "failed");
}
function download(content, type, name) {
    const link = document.createElement("a");
    link.href = URL.createObjectURL(new Blob([content], { type }));
    link.download = name;
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 30000);
}
function receive({data}) {
    if (data.id !== revision) return;
    clearTimeout(timeout);
    if (data.error) {
        if (data.trapped) stopWorker();
        failure(data.error);
        return;
    }
    if (data.bytes) {
        download(data.bytes, "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", "main.xlsx");
    } else {
        result = data.result;
        $("#size").textContent = result.count + " rows × " + result.width + " cols";
        render();
    }
    status(result.count > 100 || result.width > 30 ? "Preview limited · full download" : "Compiled locally", "ready");
}
function run(excel = false) {
    const { "main.csvpp": source, ...files } = project.files;
    try {
        if (!worker) {
            worker = new Worker(new URL("./worker.js", import.meta.url), {type: "module"});
            worker.onmessage = receive;
            worker.onerror = event => {
                stopWorker();
                failure(event.message || "Could not load the compiler. Check your connection and reload.");
            };
        }
        clearTimeout(timeout);
        timeout = setTimeout(() => {
            stopWorker();
            failure("Compilation timed out. Check your input or try a smaller sheet.");
        }, 30000);
        worker.postMessage({ id: revision, source, options: { files, delimiter: project.delimiter }, excel });
    } catch (error) {
        stopWorker();
        failure(String(error));
    }
}
function schedule(delay = 250) {
    revision++;
    clearTimeout(timer);
    clearTimeout(timeout);
    $("#size").textContent = "";
    status(worker ? "Compiling…" : "Loading compiler…", "busy");
    timer = setTimeout(() => run(), delay);
}
$("#saveCsv").onclick = () => download(result.csv, "text/csv;charset=utf-8", "main.csv");
$("#saveExcel").onclick = () => {
    status("Creating workbook…", "busy");
    run(true);
};
openExample();
