import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

const MAX_SECONDS = 30;

export default function DictationButton({ bookId }: { bookId: number }) {
    const [recording, setRecording] = useState(false);
    const [uploading, setUploading] = useState(false);
    const [seconds, setSeconds] = useState(0);
    const [error, setError] = useState<string | null>(null);
    const recorderRef = useRef<MediaRecorder | null>(null);
    const chunksRef = useRef<Blob[]>([]);
    const tickRef = useRef<number | null>(null);
    const limitRef = useRef<number | null>(null);

    function clearTimers() {
        if (tickRef.current !== null) window.clearInterval(tickRef.current);
        if (limitRef.current !== null) window.clearTimeout(limitRef.current);
    }

    function stopRecorder() {
        const recorder = recorderRef.current;
        if (recorder && recorder.state !== 'inactive') {
            recorder.stop();
        }
    }

    // Sayfadan ayrılırken: yarım kaydı göndermeden mikrofonu kapat.
    useEffect(() => {
        return () => {
            clearTimers();
            const recorder = recorderRef.current;
            if (recorder) {
                recorder.onstop = null;
                if (recorder.state !== 'inactive') recorder.stop();
                recorder.stream.getTracks().forEach((track) => {
                    track.stop();
                });
            }
        };
    }, []);

    function upload(audio: File) {
        router.post(
            `/books/${bookId}/dictations`,
            { audio },
            {
                preserveScroll: true,
                onStart: () => setUploading(true),
                onFinish: () => setUploading(false),
                onError: (errors) => setError(errors.audio ?? 'Kayıt gönderilemedi.'),
            },
        );
    }

    async function start() {
        setError(null);

        let stream: MediaStream;
        try {
            stream = await navigator.mediaDevices.getUserMedia({ audio: true });
        } catch {
            setError('Mikrofona erişilemedi. Tarayıcının mikrofon iznini kontrol et.');
            return;
        }

        const recorder = new MediaRecorder(stream);
        chunksRef.current = [];

        recorder.ondataavailable = (event) => {
            chunksRef.current.push(event.data);
        };

        recorder.onstop = () => {
            clearTimers();
            stream.getTracks().forEach((track) => {
                track.stop();
            });
            setRecording(false);

            const blob = new Blob(chunksRef.current, { type: recorder.mimeType });
            upload(new File([blob], 'dictation.webm', { type: recorder.mimeType }));
        };

        recorder.start();
        recorderRef.current = recorder;
        setSeconds(0);
        setRecording(true);

        tickRef.current = window.setInterval(() => {
            setSeconds((value) => value + 1);
        }, 1000);
        limitRef.current = window.setTimeout(stopRecorder, MAX_SECONDS * 1000);
    }

    function toggle() {
        if (recording) {
            stopRecorder();
        } else {
            void start();
        }
    }

    return (
        <div className="flex items-center gap-3">
            <button
                type="button"
                onClick={toggle}
                disabled={uploading}
                aria-label={recording ? 'Kaydı durdur' : 'Sesli alıntı kaydet'}
                className={`rounded-full px-3 py-2 text-white disabled:opacity-50 ${recording ? 'bg-red-600' : 'bg-black'}`}
            >
                {recording ? '⏹️' : '🎙️'}
            </button>
            {recording && (
                <span className="font-mono text-sm text-red-700">
                    {seconds}s / {MAX_SECONDS}s
                </span>
            )}
            {uploading && <span className="text-sm text-gray-600">Gönderiliyor…</span>}
            {error && <span className="text-sm text-red-600">{error}</span>}
        </div>
    );
}
