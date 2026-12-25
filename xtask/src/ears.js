if (!window.dasEar) {
    window.dasEar = { on: false, parts: [], rate: 0 };
    const code = `registerProcessor('das-ear', class extends AudioWorkletProcessor {
        constructor() { super(); this.kept = new Int16Array(8192); this.at = 0; }
        process([[left, right = left]]) {
            for (let i = 0; i < 128; i++) {
                for (const side of [left, right]) this.kept[this.at++] = Math.max(-1, Math.min(1, side ? side[i] : 0)) * 32767;
            }
            if (this.at === 8192) { this.port.postMessage(this.kept.slice()); this.at = 0; }
            return true;
        }
    })`;
    const connect = AudioNode.prototype.connect;
    AudioNode.prototype.connect = function (to, ...more) {
        const made = connect.call(this, to, ...more), context = this.context;
        if (to === context.destination && !window.dasEar.rate) {
            window.dasEar.rate = context.sampleRate;
            context.audioWorklet.addModule(URL.createObjectURL(new Blob([code], { type: 'text/javascript' }))).then(() => {
                const ear = new AudioWorkletNode(context, 'das-ear', { numberOfOutputs: 1 });
                ear.port.onmessage = ({ data }) => { if (window.dasEar.on) window.dasEar.parts.push(data); };
                connect.call(this, ear);
                connect.call(ear, context.destination);
                window.dasEar.tap = () => { const out = context.createMediaStreamDestination(); connect.call(this, out); return out.stream; };
            }, (why) => { window.dasEar.why = String(why); });
        }
        return made;
    };
    window.dasEar.file = () => {
        const { parts, rate } = window.dasEar, size = parts.length * 16384;
        const file = new Uint8Array(44 + size), head = new DataView(file.buffer);
        const word = (at, text) => [...text].forEach((c, i) => head.setUint8(at + i, c.charCodeAt(0)));
        word(0, 'RIFF'); head.setUint32(4, 36 + size, true); word(8, 'WAVEfmt '); head.setUint32(16, 16, true);
        head.setUint16(20, 1, true); head.setUint16(22, 2, true); head.setUint32(24, rate, true);
        head.setUint32(28, rate * 4, true); head.setUint16(32, 4, true); head.setUint16(34, 16, true);
        word(36, 'data'); head.setUint32(40, size, true);
        parts.forEach((part, i) => file.set(new Uint8Array(part.buffer), 44 + i * 16384));
        let text = '';
        for (let i = 0; i < file.length; i += 32768) text += String.fromCharCode(...file.subarray(i, i + 32768));
        return 'wav:' + btoa(text);
    };
}
