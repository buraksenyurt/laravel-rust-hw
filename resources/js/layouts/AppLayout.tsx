import { Link } from '@inertiajs/react';
import { useEchoPublic } from '@laravel/echo-react';
import { useState, type ReactNode } from 'react';

type DictationProcessed = { succeeded: boolean; book_id: number; book_title: string };
type Toast = DictationProcessed & { id: number };

export default function AppLayout({ children }: { children: ReactNode }) {
    const [toasts, setToasts] = useState<Toast[]>([]);

    useEchoPublic<DictationProcessed>('dictations', 'DictationProcessed', (event) => {
        setToasts((current) => [...current, { ...event, id: Date.now() }]);
    });

    function dismiss(id: number) {
        setToasts((current) => current.filter((toast) => toast.id !== id));
    }

    return (
        <>
            {children}
            <div className="fixed right-4 bottom-4 flex w-80 flex-col gap-2">
                {toasts.map((toast) => (
                    <div
                        key={toast.id}
                        role="status"
                        className={`rounded p-3 text-sm shadow ${toast.succeeded ? 'bg-green-100' : 'bg-red-100'}`}
                    >
                        <p>
                            {toast.succeeded
                                ? `🎙️ "${toast.book_title}" için sesli notun hazır.`
                                : `⚠️ "${toast.book_title}" için sesli not çevrilemedi.`}
                        </p>
                        <div className="mt-2 flex gap-3">
                            {toast.succeeded && (
                                <Link
                                    href={`/books/${toast.book_id}`}
                                    onClick={() => dismiss(toast.id)}
                                    className="underline"
                                >
                                    Alıntıya git
                                </Link>
                            )}
                            <button type="button" onClick={() => dismiss(toast.id)} className="underline">
                                Kapat
                            </button>
                        </div>
                    </div>
                ))}
            </div>
        </>
    );
}
