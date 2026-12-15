import { Form, Head, Link, usePage } from '@inertiajs/react';
import type { Book } from '@/types/models';

export default function Show({ book }: { book: Book }) {
    const { flash } = usePage();

    return (
        <>
            <Head title={book.title} />
            <main className="mx-auto max-w-2xl p-8">
                {typeof flash.toast === 'string' && (
                    <p role="status" className="mb-4 rounded bg-green-100 p-3 text-green-800">
                        {flash.toast}
                    </p>
                )}

                <Link href="/books" className="text-sm underline">
                    Tüm kitaplar
                </Link>

                <h1 className="mt-4 text-3xl font-semibold">{book.title}</h1>
                <p className="mt-1 text-gray-600">
                    {book.author} · {new Date(book.discussed_on).toLocaleDateString('tr-TR')}
                </p>

                {book.notes ? (
                    <p className="mt-6 whitespace-pre-line">{book.notes}</p>
                ) : (
                    <p className="mt-6 text-sm text-gray-500">Bu kitap için henüz not yok.</p>
                )}

                <section className="mt-10">
                    <h2 className="mb-4 text-xl font-semibold">Alıntılar</h2>

                    <Form
                        action={`/books/${book.id}/quotes`}
                        method="post"
                        resetOnSuccess
                        className="mb-6 flex flex-col gap-3"
                    >
                        {({ errors, processing }) => (
                            <>
                                <textarea
                                    name="body"
                                    rows={3}
                                    placeholder="Satır arasından..."
                                    className="rounded border p-2"
                                />
                                {errors.body && <span className="text-sm text-red-600">{errors.body}</span>}

                                <input
                                    type="number"
                                    name="page"
                                    placeholder="Sayfa (isteğe bağlı)"
                                    className="w-48 rounded border p-2"
                                />
                                {errors.page && <span className="text-sm text-red-600">{errors.page}</span>}

                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="w-fit rounded bg-black px-4 py-2 text-white"
                                >
                                    Alıntıyı ekle
                                </button>
                            </>
                        )}
                    </Form>

                    <ul className="flex flex-col gap-3">
                        {(book.quotes ?? []).map((quote) => (
                            <li key={quote.id} className="rounded border-l-4 border-black/20 bg-gray-50 p-4">
                                <p className="italic">“{quote.body}”</p>
                                <div className="mt-2 flex items-center justify-between text-sm text-gray-600">
                                    <span>{quote.page ? `s. ${quote.page}` : ''}</span>
                                    <Link
                                        href={`/books/${book.id}/quotes/${quote.id}`}
                                        method="delete"
                                        as="button"
                                        preserveScroll
                                        className="underline"
                                    >
                                        Sil
                                    </Link>
                                </div>
                            </li>
                        ))}
                    </ul>
                </section>
            </main>
        </>
    );
}
