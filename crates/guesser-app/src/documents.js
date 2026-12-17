const data = await dioxus.recv();
if (window.documentsBridge) {
    return await new Promise(resolve => {
        documentsBridge.onmessage = event => resolve(JSON.parse(event.data).result);
        documentsBridge.postMessage(data === null ? "" : data);
    });
}
if (document.querySelector(".android")) return null;
if (data !== null) {
    const a = document.createElement('a');
    a.href = URL.createObjectURL(new Blob([data], {type:'application/json'}));
    a.download = "SardiniaGuesser.json";
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 30000);
    return "";
}
return await new Promise(resolve => {
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = '.json,application/json';
    input.oncancel = () => resolve(null);
    input.onchange = async () => {
        const f = input.files[0];
        try { resolve(f && f.size <= 8388608 ? await f.text() : null); }
        catch { resolve(null); }
    };
    input.click();
});
