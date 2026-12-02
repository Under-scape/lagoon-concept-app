import { HttpClient } from '@angular/common/http';
import { inject, isDevMode, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

@Service()
export class Api {

    private readonly http = inject(HttpClient);
    private readonly api_url = isDevMode() ? 'http://localhost:3030/api' : '/api'

    public login(id: string, password: string): Promise<{status: number, data?: {jwt: string}, message?: string}> {
        return firstValueFrom<any>(
            this.http.post(this.api_url+'/login', {id, password})
        )
    }
}