import { HttpClient } from '@angular/common/http';
import { inject, isDevMode, Service, signal } from '@angular/core';
import { firstValueFrom } from 'rxjs';

export type User = {id: string, display_name: string, avatar: string, is_admin: boolean};

@Service()
export class Api {

    private readonly http = inject(HttpClient);
    private readonly api_url = isDevMode() ? 'http://localhost:3030/api' : '/api'

    public user = signal<User>({id: '', display_name: '', avatar: '', is_admin: false});

    public login(id: string, password: string): Promise<{status: number, data?: {jwt: string}, message?: string}> {
        return firstValueFrom<any>(
            this.http.post(this.api_url+'/login', {id, password})
        )
    }

    public me(jwt: string): Promise<{data: User}> {
        return firstValueFrom<any>(
            this.http.get(this.api_url+'/users/me', {headers: {'X-JWT': jwt}})
        )
    }   
}