import { Head, Link, router } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

import type { Book } from '@/types/models';
import AppLayout from '@/layouts/AppLayout';

type Result = {
    outcome: 'blocked' | 'deleted' | 'unexpected';
    url: string;
    foreign: boolean;
    code: number;
};

function xsrfToken(): string {
    const cookie = document.cookie.split('; ').find((part) => part.startsWith('XSRF-TOKEN='));

    return cookie ? decodeURIComponent(cookie.slice('XSRF-TOKEN='.length)) : '';
}

export default function ScopeBindings({ books }: { books: Book[] }) {
    const quotes = books.flatMap((book) => (book.quotes ?? []).map((quote) => ({ ...quote, bookTitle: book.title })));

    const [bookId, setBookId] = useState(books[0]?.id ?? 0);
    const [quoteId, setQuoteId] = useState(quotes[0]?.id ?? 0);
    const [result, setResult] = useState<Result | null>(null);

    const selectedQuote = quotes.find((quote) => quote.id === quoteId);
    const foreign = selectedQuote !== undefined && selectedQuote.book_id !== bookId;
    const url = `/books/${bookId}/quotes/${quoteId}`;

    async function send() {
        const response = await fetch(url, {
            method: 'DELETE',
            headers: { 'X-XSRF-TOKEN': xsrfToken() },
            redirect: 'manual',
        });

        if (response.status === 404) {
            setResult({ outcome: 'blocked', url, foreign, code: 404 });
        } else if (response.type === 'opaqueredirect') {
            setResult({ outcome: 'deleted', url, foreign, code: 302 });
        } else {
            setResult({ outcome: 'unexpected', url, foreign, code: response.status });
        }

        router.reload({ only: ['books'] });
    }

    return (
        <>
            <Head title="Laboratuvar: scope_bindings" />
            <main className="mx-auto max-w-3xl p-8">
                <Link href="/books" className="text-sm underline">
                    ← Kitaplar
                </Link>

                <h1 className="mt-4 text-2xl font-semibold">🧪 Laboratuvar: scope_bindings</h1>
                <p className="mt-2 text-gray-600">
                    Bir kitap ve bir alıntı seç. Alıntı o kitaba ait değilse, korumalı bir uygulama isteği reddetmeli.
                </p>

                <section className="mt-6 grid gap-4 rounded border p-4 sm:grid-cols-2">
                    <label className="flex flex-col gap-1">
                        Adresteki kitap
                        <select
                            value={bookId}
                            onChange={(event) => setBookId(Number(event.target.value))}
                            className="rounded border p-2"
                        >
                            {books.map((book) => (
                                <option key={book.id} value={book.id}>
                                    #{book.id} {book.title}
                                </option>
                            ))}
                        </select>
                    </label>

                    <label className="flex flex-col gap-1">
                        Silinecek alıntı
                        <select
                            value={quoteId}
                            onChange={(event) => setQuoteId(Number(event.target.value))}
                            className="rounded border p-2"
                        >
                            {quotes.map((quote) => (
                                <option key={quote.id} value={quote.id}>
                                    #{quote.id} ({quote.bookTitle}) {quote.body.slice(0, 30)}
                                </option>
                            ))}
                        </select>
                    </label>

                    <div className="sm:col-span-2">
                        <code className="block rounded bg-gray-100 p-2">DELETE {url}</code>
                        <p className={`mt-2 text-sm ${foreign ? 'text-red-700' : 'text-green-700'}`}>
                            {foreign
                                ? `⚠️ Bu alıntı "${selectedQuote?.bookTitle}" kitabına ait, adresteki kitaba değil.`
                                : '✅ Alıntı adresteki kitaba ait.'}
                        </p>
                    </div>

                    <button
                        type="button"
                        disabled={quotes.length === 0}
                        onClick={() => void send()}
                        className="w-fit rounded bg-red-600 px-4 py-2 text-white disabled:opacity-50"
                    >
                        İsteği gönder
                    </button>
                </section>

                {result && (
                    <section
                        className={`mt-6 rounded p-4 ${
                            result.outcome === 'blocked'
                                ? 'bg-green-100 text-green-900'
                                : result.foreign
                                  ? 'bg-red-100 text-red-900'
                                  : 'bg-gray-100'
                        }`}
                    >
                        <p className="font-mono text-sm">
                            DELETE {result.url} → {result.code}
                        </p>
                        {result.outcome === 'blocked' && (
                            <p className="mt-1">
                                🛡️ Engellendi. Alıntı bu kitabın alıntıları arasında bulunamadı, handler hiç çalışmadı.
                            </p>
                        )}
                        {result.outcome === 'deleted' && result.foreign && (
                            <p className="mt-1">
                                💥 Başka bir kitabın alıntısı silindi! Sunucu işlemi başarılı sayıp yönlendirdi.
                            </p>
                        )}
                        {result.outcome === 'deleted' && !result.foreign && (
                            <p className="mt-1">Alıntı kendi kitabı üzerinden silindi. Beklenen davranış.</p>
                        )}
                        {result.outcome === 'unexpected' && <p className="mt-1">Beklenmeyen bir yanıt geldi.</p>}
                    </section>
                )}

                <section className="mt-8">
                    <h2 className="mb-3 text-lg font-semibold">Veritabanındaki durum</h2>
                    <table className="w-full text-left text-sm">
                        <thead>
                            <tr className="border-b">
                                <th className="py-2">Kitap</th>
                                <th className="py-2">Alıntı id'leri</th>
                            </tr>
                        </thead>
                        <tbody>
                            {books.map((book) => (
                                <tr key={book.id} className="border-b">
                                    <td className="py-2">
                                        #{book.id} {book.title}
                                    </td>
                                    <td className="py-2 font-mono">
                                        {(book.quotes ?? []).map((quote) => `#${quote.id}`).join(', ') || '—'}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </section>
            </main>
        </>
    );
}

ScopeBindings.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
