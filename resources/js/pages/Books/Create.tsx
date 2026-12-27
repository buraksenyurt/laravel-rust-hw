import AppLayout from '@/layouts/AppLayout';
import type { ReactNode } from 'react';
import { Form, Head, Link } from '@inertiajs/react';

export default function Create() {
    return (
        <>
            <Head title="Kitap Ekle" />
            <main className="mx-auto max-w-2xl p-8">
                <h1 className="mb-6 text-2xl font-semibold">Kitap Ekle</h1>

                <Form action="/books" method="post" className="flex flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <label className="flex flex-col gap-1">
                                Kitap adı
                                <input name="title" className="rounded border p-2" />
                                {errors.title && <span className="text-sm text-red-600">{errors.title}</span>}
                            </label>

                            <label className="flex flex-col gap-1">
                                Yazar
                                <input name="author" className="rounded border p-2" />
                                {errors.author && <span className="text-sm text-red-600">{errors.author}</span>}
                            </label>

                            <label className="flex flex-col gap-1">
                                Konuşulma tarihi
                                <input type="date" name="discussed_on" className="rounded border p-2" />
                                {errors.discussed_on && (
                                    <span className="text-sm text-red-600">{errors.discussed_on}</span>
                                )}
                            </label>

                            <label className="flex flex-col gap-1">
                                Notlar
                                <textarea name="notes" rows={4} className="rounded border p-2" />
                                {errors.notes && <span className="text-sm text-red-600">{errors.notes}</span>}
                            </label>

                            <div className="flex items-center gap-4">
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded bg-black px-4 py-2 text-white"
                                >
                                    Kaydet
                                </button>
                                <Link href="/books" className="text-sm underline">
                                    Vazgeç
                                </Link>
                            </div>
                        </>
                    )}
                </Form>
            </main>
        </>
    );
}

Create.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
