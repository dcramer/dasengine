window.dasCamera ??= {
    async start() {
        const stream = await navigator.mediaDevices.getDisplayMedia({ preferCurrentTab: true, audio: false, video: { frameRate: 60, cursor: 'never', width: innerWidth * devicePixelRatio, height: innerHeight * devicePixelRatio } });
        const sound = window.dasEar?.tap?.();
        const all = new MediaStream([...stream.getVideoTracks(), ...(sound?.getAudioTracks() ?? [])]);
        const kinds = ['video/mp4;codecs="avc3.640033,mp4a.40.2"', 'video/webm;codecs="vp9,opus"'];
        const mimeType = kinds.find((kind) => MediaRecorder.isTypeSupported(kind));
        this.parts = [];
        this.recorder = new MediaRecorder(all, { mimeType, videoBitsPerSecond: 60e6, audioBitsPerSecond: 256e3 });
        this.recorder.ondataavailable = ({ data }) => this.parts.push(data);
        this.stream = stream;
        this.recorder.start(1000);
        this.began = performance.now();
        return 'recording:' + mimeType;
    },
    async roll() {
        if (this.recorder?.state === 'paused') { this.recorder.resume(); return 'recording again'; }
        return this.start();
    },
    cut() {
        if (this.recorder?.state !== 'recording') return 'nothing';
        this.recorder.pause();
        return 'paused';
    },
    async stop(name) {
        const recorder = this.recorder;
        await new Promise((then) => { recorder.onstop = then; recorder.stop(); });
        this.stream.getTracks().forEach((track) => track.stop());
        const link = document.createElement('a');
        const end = recorder.mimeType.includes('mp4') ? 'mp4' : 'webm';
        link.download = name + '.' + end;
        link.href = URL.createObjectURL(new Blob(this.parts, { type: recorder.mimeType }));
        link.click();
        return 'saved:' + link.download;
    },
};
